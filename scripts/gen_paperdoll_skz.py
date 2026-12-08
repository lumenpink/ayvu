#!/usr/bin/env python3
"""Parametric manhwa/webtoon SVG Paper-Doll generator for the closed universe `skz`."""

from pathlib import Path

SKZ_ROOT = Path(__file__).resolve().parent.parent / "universos" / "skz"


def write_svg(rel: str, body: str) -> None:
    p = SKZ_ROOT / rel
    p.parent.mkdir(parents=True, exist_ok=True)
    p.write_text(
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1000 1400">\n{body}\n</svg>\n'
    )


def generate_common_3q() -> None:
    # 1. Head base (slight 3/4 turn facing right +X, eyes at y=460, mouth at y=565)
    write_svg(
        "sprites/comum/cabeca_base.svg",
        """  <g id="camada-cabeca-base">
    <!-- Left ear (visible in 3/4 view) -->
    <path class="pele" d="M362,458 C340,455 338,515 366,522 C372,505 372,475 362,458 Z"/>
    <path class="pele-sombra" d="M352,472 C346,482 348,502 358,508"/>
    <!-- Manhwa jawline & face contour -->
    <path class="pele" d="M372,380 C372,265 628,265 636,392 C642,468 632,535 588,588 C556,624 522,638 504,638 C478,638 418,605 388,548 C368,508 368,440 372,380 Z"/>
    <!-- Subtle chin & cheek shadow -->
    <path class="pele-sombra" d="M402,566 C445,612 528,622 586,584 C548,626 480,642 402,566 Z"/>
    <!-- Subtle nose bridge & tip -->
    <path fill="none" stroke="#b98b74" stroke-width="2.5" stroke-linecap="round" d="M518,452 L530,512 Q522,522 508,520"/>
  </g>""",
    )

    # 2. Body base (neck + clavicles + upper torso aligned to shoulders 330,740 and 670,740)
    write_svg(
        "sprites/comum/corpo_padrao.svg",
        """  <g id="camada-corpo-base">
    <!-- Neck -->
    <path class="pele" d="M438,605 L432,728 Q500,762 566,728 L558,600 Z"/>
    <path class="pele-sombra" d="M440,612 Q500,665 558,610 L559,645 Q500,685 438,645 Z"/>
    <!-- Shoulders & upper torso -->
    <path class="pele" d="M432,718 C395,728 350,735 330,740 C302,750 285,840 278,1360 L722,1360 C715,840 698,750 670,740 C650,735 605,728 566,718 Q500,758 432,718 Z"/>
    <!-- Clavicle lines -->
    <path fill="none" stroke="#b98b74" stroke-width="2.5" stroke-linecap="round" d="M405,758 Q455,775 492,768"/>
    <path fill="none" stroke="#b98b74" stroke-width="2.5" stroke-linecap="round" d="M595,758 Q545,775 508,768"/>
  </g>""",
    )

    # 3. Casual layered jacket/knit sweater
    write_svg(
        "sprites/comum/roupa_padrao.svg",
        """  <g id="camada-roupa">
    <!-- Inner knit shirt -->
    <path class="roupa-secundaria" d="M428,720 Q500,785 572,720 L620,1365 L380,1365 Z"/>
    <!-- Outer jacket -->
    <path class="roupa-primaria" d="M428,720 C385,732 342,736 322,744 C290,762 270,880 262,1370 L446,1370 L465,860 L428,720 Z"/>
    <path class="roupa-primaria" d="M572,720 C615,732 658,736 678,744 C710,762 730,880 738,1370 L554,1370 L535,860 L572,720 Z"/>
    <!-- Lapels -->
    <path class="roupa-secundaria" d="M428,720 L465,860 L418,895 L392,775 Z"/>
    <path class="roupa-secundaria" d="M572,720 L535,860 L582,895 L608,775 Z"/>
    <!-- Soft fold shadows -->
    <path class="sombra-suave" d="M322,744 C315,920 330,1140 345,1370 L372,1370 C355,1140 340,920 345,750 Z"/>
  </g>""",
    )


def generate_expressions_3q() -> None:
    # Neutro
    write_svg(
        "sprites/comum/expressoes/neutro.svg",
        """  <g id="camada-expressao">
    <!-- Left eye (448, 460) & Right eye (568, 460) -->
    <path class="olhos" d="M418,460 Q448,442 476,458 Q448,472 418,460 Z"/>
    <path class="olhos" d="M540,458 Q568,442 596,460 Q568,472 540,458 Z"/>
    <circle class="iris" cx="452" cy="459" r="11"/>
    <circle class="iris" cx="564" cy="459" r="11"/>
    <circle cx="448" cy="455" r="3.5" fill="#ffffff"/>
    <circle cx="560" cy="455" r="3.5" fill="#ffffff"/>
    <path fill="none" stroke="#2b2320" stroke-width="4.5" stroke-linecap="round" d="M416,458 Q448,440 478,456"/>
    <path fill="none" stroke="#2b2320" stroke-width="4.5" stroke-linecap="round" d="M538,456 Q568,440 598,458"/>
    <!-- Eyebrows -->
    <path class="sobrancelhas" d="M414,430 Q448,422 480,432"/>
    <path class="sobrancelhas" d="M536,432 Q568,422 600,430"/>
    <!-- Mouth (500, 565) -->
    <path class="boca" d="M484,565 Q504,569 526,564"/>
  </g>""",
    )

    # Envergonhado (soft averted gaze, raised inner brows, blush)
    write_svg(
        "sprites/comum/expressoes/envergonhado.svg",
        """  <g id="camada-expressao">
    <ellipse class="rubor" cx="430" cy="508" rx="34" ry="13"/>
    <ellipse class="rubor" cx="578" cy="508" rx="30" ry="12"/>
    <path class="olhos" d="M418,462 Q448,446 476,460 Q448,473 418,462 Z"/>
    <path class="olhos" d="M540,460 Q568,446 596,462 Q568,473 540,460 Z"/>
    <circle class="iris" cx="458" cy="461" r="11"/>
    <circle class="iris" cx="570" cy="461" r="11"/>
    <circle cx="454" cy="457" r="3.5" fill="#ffffff"/>
    <circle cx="566" cy="457" r="3.5" fill="#ffffff"/>
    <path fill="none" stroke="#2b2320" stroke-width="4.5" stroke-linecap="round" d="M416,460 Q448,444 478,458"/>
    <path fill="none" stroke="#2b2320" stroke-width="4.5" stroke-linecap="round" d="M538,458 Q568,444 598,460"/>
    <path class="sobrancelhas" d="M414,436 Q448,420 480,425"/>
    <path class="sobrancelhas" d="M536,425 Q568,420 600,436"/>
    <path class="boca" d="M488,566 Q504,562 522,566"/>
  </g>""",
    )

    # Apaixonado (warm gentle eyes, subtle smile, deeper blush)
    write_svg(
        "sprites/comum/expressoes/apaixonado.svg",
        """  <g id="camada-expressao">
    <ellipse class="rubor" cx="430" cy="508" rx="38" ry="15"/>
    <ellipse class="rubor" cx="578" cy="508" rx="34" ry="14"/>
    <path class="olhos" d="M418,461 Q448,443 476,459 Q448,473 418,461 Z"/>
    <path class="olhos" d="M540,459 Q568,443 596,461 Q568,473 540,459 Z"/>
    <circle class="iris" cx="453" cy="459" r="12"/>
    <circle class="iris" cx="565" cy="459" r="12"/>
    <circle cx="449" cy="454" r="4" fill="#ffffff"/>
    <circle cx="561" cy="454" r="4" fill="#ffffff"/>
    <circle cx="458" cy="464" r="2" fill="#ffffff"/>
    <circle cx="570" cy="464" r="2" fill="#ffffff"/>
    <path fill="none" stroke="#2b2320" stroke-width="4.5" stroke-linecap="round" d="M416,459 Q448,441 478,457"/>
    <path fill="none" stroke="#2b2320" stroke-width="4.5" stroke-linecap="round" d="M538,457 Q568,441 598,459"/>
    <path class="sobrancelhas" d="M414,428 Q448,416 480,426"/>
    <path class="sobrancelhas" d="M536,426 Q568,416 600,428"/>
    <path class="boca" d="M482,563 Q504,576 528,562"/>
  </g>""",
    )


def generate_hairs_3q() -> None:
    # Hyunjin: long dark parted hair reaching past shoulders + parted curtain bangs
    write_svg(
        "sprites/hyunjin/cabelo.svg",
        """  <g id="camada-cabelo-tras">
    <path class="cabelo-sombra" d="M335,345 C305,460 295,620 315,795 C345,815 395,785 415,735 L595,735 C615,785 655,805 680,780 C700,620 695,460 660,340 C625,220 370,220 335,345 Z"/>
  </g>
  <g id="camada-cabelo-frente">
    <!-- Left curtain bang -->
    <path class="cabelo" d="M505,255 C415,245 345,310 340,420 C338,495 348,580 365,645 C382,575 385,485 395,415 C415,355 460,320 505,310 Z"/>
    <!-- Right curtain bang + side strand -->
    <path class="cabelo" d="M505,255 C595,250 658,315 662,425 C664,495 654,575 638,635 C625,565 622,475 610,415 C592,355 548,320 505,310 Z"/>
    <!-- Crown & wisps -->
    <path class="cabelo" d="M362,330 C395,225 612,225 642,335 C595,288 535,282 505,308 C475,282 415,288 362,330 Z"/>
    <path class="cabelo-brilho" d="M405,286 Q505,260 600,286 Q505,274 405,286 Z"/>
  </g>""",
    )

    # Felix: medium layered hair with wispy textured bangs
    write_svg(
        "sprites/felix/cabelo.svg",
        """  <g id="camada-cabelo-tras">
    <path class="cabelo-sombra" d="M340,350 C318,450 322,555 348,640 L650,640 C676,555 680,450 658,350 C630,225 368,225 340,350 Z"/>
  </g>
  <g id="camada-cabelo-frente">
    <!-- Layered top & textured bangs -->
    <path class="cabelo" d="M352,370 C362,230 636,230 648,370 C628,338 602,352 586,422 C572,375 552,352 528,432 C510,368 486,368 468,432 C446,352 426,375 412,422 C396,352 372,338 352,370 Z"/>
    <!-- Side locks framing jaw -->
    <path class="cabelo" d="M352,368 C338,445 345,525 375,575 C382,515 380,445 392,390 Z"/>
    <path class="cabelo" d="M648,368 C662,445 655,525 628,575 C620,515 622,445 610,390 Z"/>
    <path class="cabelo-brilho" d="M412,294 Q500,268 588,294 Q500,282 412,294 Z"/>
  </g>""",
    )


def generate_profile_sprites() -> None:
    """Generates side-profile SVG layers facing right (+X) for `olho_no_olho` and `beijo`."""
    # Profile head + neck + shoulders facing right (+X)
    write_svg(
        "sprites/comum/perfil_cabeca_base.svg",
        """  <g id="camada-cabeca-base">
    <path class="pele" d="M370,380 C370,260 575,260 598,378 C606,408 612,432 632,468 C638,478 632,488 616,492 C618,505 618,518 610,528 C614,540 606,554 596,562 C595,588 575,612 536,618 C470,628 370,565 370,380 Z"/>
    <!-- Ear on visible left side -->
    <path class="pele" d="M446,455 C422,452 420,512 448,518 C456,502 456,472 446,455 Z"/>
    <path class="pele-sombra" d="M436,470 C430,482 432,500 442,506"/>
    <path class="pele-sombra" d="M488,592 C528,608 568,600 588,574 C568,612 524,622 488,592 Z"/>
  </g>""",
    )

    write_svg(
        "sprites/comum/perfil_exp_apaixonado.svg",
        """  <g id="camada-expressao">
    <ellipse class="rubor" cx="555" cy="502" rx="34" ry="14"/>
    <!-- Side-profile eye at x=562, y=458 -->
    <path class="olhos" d="M538,458 Q562,444 584,458 Q562,470 538,458 Z"/>
    <circle class="iris" cx="572" cy="458" r="10"/>
    <circle cx="569" cy="454" r="3.5" fill="#ffffff"/>
    <path fill="none" stroke="#2b2320" stroke-width="4.5" stroke-linecap="round" d="M536,456 Q562,442 586,456"/>
    <path class="sobrancelhas" d="M534,428 Q562,418 588,430"/>
    <path class="boca" d="M594,536 Q604,542 612,534"/>
  </g>""",
    )

    write_svg(
        "sprites/hyunjin/perfil_cabelo.svg",
        """  <g id="camada-cabelo-tras">
    <path class="cabelo-sombra" d="M352,350 C318,470 310,630 335,790 L470,750 L495,580 C455,540 435,440 450,340 Z"/>
  </g>
  <g id="camada-cabelo-frente">
    <path class="cabelo" d="M360,340 C385,220 585,225 606,358 C572,315 515,315 478,365 C462,425 475,515 495,585 C462,535 445,445 452,375 C425,365 385,375 360,340 Z"/>
    <path class="cabelo" d="M545,305 C578,318 602,360 606,408 C590,375 570,348 545,305 Z"/>
    <path class="cabelo-brilho" d="M405,280 Q495,258 565,288 Q495,272 405,280 Z"/>
  </g>""",
    )

    write_svg(
        "sprites/felix/perfil_cabelo.svg",
        """  <g id="camada-cabelo-tras">
    <path class="cabelo-sombra" d="M355,355 C330,455 338,560 365,645 L475,645 L490,565 C455,520 442,430 455,345 Z"/>
  </g>
  <g id="camada-cabelo-frente">
    <path class="cabelo" d="M362,350 C385,225 585,228 606,365 C585,335 555,342 540,395 C520,348 492,345 470,390 C445,350 405,355 362,350 Z"/>
    <path class="cabelo-brilho" d="M410,285 Q495,264 562,292 Q495,276 410,285 Z"/>
  </g>""",
    )


def main() -> None:
    generate_common_3q()
    generate_expressions_3q()
    generate_hairs_3q()
    generate_profile_sprites()
    print("Generated clean Paper-Doll 3/4 and profile SVGs in", SKZ_ROOT)


if __name__ == "__main__":
    main()
