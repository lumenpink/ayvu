#!/usr/bin/env python3
"""
Pipeline de processamento e binarização estrita 1-bit para assets do Ayvu (Comic Chat style).
Garante:
1. NENHUM tom de cinza (grayscale zero: valores são estritamente 0 ou 255).
2. Nimbus mask sólida e opaca no corpo dos personagens (alpha=255, fill branco nos detalhes internos).
3. Fundo exterior estritamente transparente (alpha=0).
4. Auto-crop inteligente preservando proporções.
"""

import sys
import numpy as np
from PIL import Image
from scipy import ndimage

def process_character_1bit(input_path, output_path, target_height=396, threshold_bg=215, threshold_ink=135):
    img = Image.open(input_path).convert('RGB')
    arr = np.array(img)
    gray = 0.299 * arr[:, :, 0] + 0.587 * arr[:, :, 1] + 0.114 * arr[:, :, 2]
    
    # Detecção de fundo externo via flood-fill a partir das bordas
    is_white = (gray > threshold_bg)
    bg_mask = np.zeros_like(is_white, dtype=bool)
    bg_mask[0, :] = is_white[0, :]
    bg_mask[-1, :] = is_white[-1, :]
    bg_mask[:, 0] = is_white[:, 0]
    bg_mask[:, -1] = is_white[:, -1]
    
    struct = ndimage.generate_binary_structure(2, 2)
    bg_mask = ndimage.binary_dilation(bg_mask, structure=struct, iterations=1) & is_white
    for _ in range(1000):
        new_bg = ndimage.binary_dilation(bg_mask, structure=struct) & is_white
        if np.array_equal(new_bg, bg_mask):
            break
        bg_mask = new_bg
        
    char_mask = ~bg_mask
    
    # Achar bounding box do personagem
    rows = np.any(char_mask, axis=1)
    cols = np.any(char_mask, axis=0)
    if not np.any(rows) or not np.any(cols):
        print(f"Erro: nenhum personagem encontrado em {input_path}")
        return
    ymin, ymax = np.where(rows)[0][[0, -1]]
    xmin, xmax = np.where(cols)[0][[0, -1]]
    
    # Binarização estrita dentro do corpo:
    # < threshold_ink -> 0 (preto), >= threshold_ink -> 255 (branco nimbus)
    lum = np.where(char_mask, np.where(gray < threshold_ink, 0, 255), 255).astype(np.uint8)
    alpha = np.where(char_mask, 255, 0).astype(np.uint8)
    
    # Crop da bounding box com margem mínima de 2px
    pad = 2
    ymin = max(0, ymin - pad)
    ymax = min(lum.shape[0], ymax + pad)
    xmin = max(0, xmin - pad)
    xmax = min(lum.shape[1], xmax + pad)
    
    lum_crop = lum[ymin:ymax, xmin:xmax]
    alpha_crop = alpha[ymin:ymax, xmin:xmax]
    
    # Montar imagem RGBA
    # RGB é preto onde lum==0, branco onde lum==255
    r = lum_crop
    g = lum_crop
    b = lum_crop
    rgba_arr = np.dstack([r, g, b, alpha_crop])
    rgba_img = Image.fromarray(rgba_arr, mode='RGBA')
    
    # Redimensionar usando NEAREST para PRESERVAR 1-BIT ESTRITO (sem introduzir antialiasing cinza!)
    aspect = rgba_img.width / rgba_img.height
    target_width = int(round(target_height * aspect))
    resized = rgba_img.resize((target_width, target_height), Image.Resampling.NEAREST)
    
    # Verificação estrita de ausência de grayscale
    out_arr = np.array(resized)
    unique_rgb = np.unique(out_arr[:, :, :3])
    unique_a = np.unique(out_arr[:, :, 3])
    print(f"[{output_path}] Tamanho: {resized.size} | Cores RGB únicas: {unique_rgb} | Alfas únicos: {unique_a}")
    assert set(unique_rgb).issubset({0, 255}), "VIOLAÇÃO: tons de cinza detectados em RGB!"
    assert set(unique_a).issubset({0, 255}), "VIOLAÇÃO: transparência parcial detectada!"
    
    resized.save(output_path, 'PNG', optimize=True)
    print(f"Salvo com sucesso: {output_path}")

def process_backdrop_1bit(input_path, output_path, target_width=800, threshold_ink=130):
    img = Image.open(input_path).convert('RGB')
    arr = np.array(img)
    gray = 0.299 * arr[:, :, 0] + 0.587 * arr[:, :, 1] + 0.114 * arr[:, :, 2]
    
    # Binarização estrita 1-bit
    bin_arr = np.where(gray < threshold_ink, 0, 255).astype(np.uint8)
    bin_img = Image.fromarray(bin_arr, mode='L')
    
    # Redimensionamento com NEAREST para não criar degradês cinzas
    aspect = bin_img.height / bin_img.width
    target_height = int(round(target_width * aspect))
    resized = bin_img.resize((target_width, target_height), Image.Resampling.NEAREST)
    
    # Converte para 1-bit nativo (modo '1')
    out_1bit = resized.convert('1')
    
    unique_vals = np.unique(np.array(resized))
    print(f"[{output_path}] Tamanho: {resized.size} | Níveis únicos: {unique_vals}")
    assert set(unique_vals).issubset({0, 255}), "VIOLAÇÃO: tons de cinza no backdrop!"
    
    resized.save(output_path, 'PNG', optimize=True)
    print(f"Backdrop salvo com sucesso: {output_path}")

if __name__ == '__main__':
    # Testar com Arti original
    process_character_1bit(
        '/home/lumen/.gemini/antigravity-cli/brain/fac5369b-fd50-4b69-95e7-ad8fa6ab4995/arti_avatar_comic_chat_1791483301291.jpg',
        '/home/lumen/src/ayvu/site/preview/arti_1bit.png',
        target_height=396
    )
    # Testar com Capivara aprovada
    process_character_1bit(
        '/home/lumen/.gemini/antigravity-cli/brain/51f6caea-0d2c-475b-bf59-6905667f0144/ufsc_capivara_comic_chat_1794390134290.jpg',
        '/home/lumen/src/ayvu/site/preview/capivara_1bit.png',
        target_height=360,
        threshold_ink=140
    )
    # Testar com Jacaré de cauda única
    process_character_1bit(
        '/home/lumen/.gemini/antigravity-cli/brain/51f6caea-0d2c-475b-bf59-6905667f0144/jacare_mascot_comic_chat_1794390871939.jpg',
        '/home/lumen/src/ayvu/site/preview/jacare_1bit.png',
        target_height=380,
        threshold_ink=135
    )
    # Testar com HU Backdrop
    process_backdrop_1bit(
        '/home/lumen/.gemini/antigravity-cli/brain/51f6caea-0d2c-475b-bf59-6905667f0144/hu_fachada_comic_chat_1794390883274.jpg',
        '/home/lumen/src/ayvu/site/preview/hu_fachada_1bit.png',
        target_width=800,
        threshold_ink=135
    )
