#!/usr/bin/env python3
"""Generate EastSideRepair JSON content (lessons, cases, GPUs, achievements)."""
from __future__ import annotations

import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1] / "content"


def L(fr: str, en: str) -> dict:
    return {"fr": fr, "en": en}


def dump(path: Path, data) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")


def qcm(qid, fr, en, choices, answer, efr, een):
    return {
        "id": qid,
        "prompt": L(fr, en),
        "choices": [L(a, b) for a, b in choices],
        "answer_index": answer,
        "explain": L(efr, een),
    }


def num(eid, fr, en, answer, unit, efr, een, tol=0.05):
    return {
        "id": eid,
        "prompt": L(fr, en),
        "answer_kind": "numeric",
        "answer": answer,
        "unit": unit,
        "tolerance": tol,
        "explain": L(efr, een),
    }


def choice(eid, fr, en, choices, answer, efr, een):
    return {
        "id": eid,
        "prompt": L(fr, en),
        "answer_kind": "choice",
        "choices": [L(a, b) for a, b in choices],
        "answer_index": answer,
        "explain": L(efr, een),
    }


def lesson(**kwargs):
    kwargs.setdefault("stub", False)
    kwargs.setdefault("minutes", 60)
    kwargs.setdefault("qcm", [])
    kwargs.setdefault("sections", [])
    kwargs.setdefault("unlocks_cases", [])
    return kwargs


def theory(fr_t, en_t, fr_b, en_b):
    return {"kind": "theory", "title": L(fr_t, en_t), "body": L(fr_b, en_b)}


def recap(fr_b, en_b):
    return {
        "kind": "recap",
        "title": L("Récap", "Recap"),
        "body": L(fr_b, en_b),
    }


def exercise(items, fr="TD / Exercices", en="Workshop / Exercises"):
    return {"kind": "exercise", "title": L(fr, en), "items": items}


def interactive(widget, fr, en):
    return {"kind": "interactive", "widget": widget, "title": L(fr, en)}


LESSONS = []

# --- Remedial ---
LESSONS.append(
    lesson(
        id="r01",
        track="remedial",
        order=1,
        month=0,
        day=1,
        title=L("Les atomes et les électrons", "Atoms and electrons"),
        summary=L(
            "De quoi est faite la matière, et pourquoi certains matériaux laissent passer le courant.",
            "What matter is made of, and why some materials let current through.",
        ),
        sections=[
            theory(
                "Cours magistral",
                "Lecture",
                """Tout ce que tu touches est fait d'atomes. Un atome a un noyau (protons + neutrons) et, autour, des électrons.

Les électrons sont minuscules et portent une charge négative. Dans le cuivre ou l'or, certains électrons sont peu attachés : ils peuvent se déplacer. Ces matériaux sont des conducteurs.

Dans le plastique, le verre ou le caoutchouc, les électrons restent collés. Ce sont des isolants. Une carte graphique mélange les deux : des pistes en cuivre (conducteur) sur un support isolant.

Tu n'as pas besoin de chimie avancée ici. Retiens seulement : courant électrique = déplacement d'électrons dans un conducteur.""",
                """Everything you touch is made of atoms. An atom has a nucleus (protons + neutrons) and electrons around it.

Electrons are tiny and negatively charged. In copper or gold, some electrons are loosely held and can move. Those materials are conductors.

In plastic, glass or rubber, electrons stay put. Those are insulators. A graphics card mixes both: copper traces (conductor) on an insulating board.

You do not need advanced chemistry here. Remember: electric current = electrons moving in a conductor.""",
            ),
            exercise(
                [
                    choice(
                        "r01e1",
                        "Un électron porte une charge…",
                        "An electron carries a … charge",
                        [("positive", "positive"), ("négative", "negative"), ("nulle", "zero")],
                        1,
                        "L'électron est négatif. Le proton est positif.",
                        "The electron is negative. The proton is positive.",
                    ),
                    choice(
                        "r01e2",
                        "Le cuivre est surtout utilisé sur une carte parce que…",
                        "Copper is used on a board mainly because…",
                        [
                            ("c'est un isolant", "it is an insulator"),
                            ("c'est un bon conducteur", "it is a good conductor"),
                            ("c'est du plastique", "it is plastic"),
                        ],
                        1,
                        "Les pistes d'une GPU sont en cuivre.",
                        "GPU traces are copper.",
                    ),
                ]
            ),
            recap(
                "Atome = noyau + électrons. Conducteur = électrons libres. Isolant = électrons bloqués.",
                "Atom = nucleus + electrons. Conductor = free electrons. Insulator = stuck electrons.",
            ),
        ],
    )
)

LESSONS.append(
    lesson(
        id="r02",
        track="remedial",
        order=2,
        month=0,
        day=2,
        title=L("Unités et notation scientifique", "Units and scientific notation"),
        summary=L(
            "milli, kilo, et écrire 0,01 A sans se tromper.",
            "milli, kilo, and writing 0.01 A without getting lost.",
        ),
        qcm=[
            qcm(
                "r02q1",
                "Un électron est…",
                "An electron is…",
                [("positif", "positive"), ("négatif", "negative"), ("un isolant", "an insulator")],
                1,
                "Charge négative.",
                "Negative charge.",
            )
        ],
        sections=[
            theory(
                "Cours magistral",
                "Lecture",
                """En électronique on jongle avec des nombres très petits ou très grands.

- 1 A = 1000 mA (milliampère)
- 1 mA = 1000 µA
- 1 kΩ = 1000 Ω
- 1 MΩ = 1 000 000 Ω
- 1 V = 1000 mV

La notation scientifique évite les zéros : 0,01 A = 1 × 10⁻² A = 10 mA.

Sur un GPU tu verras souvent 12 V, 1,8 V, 0,9 V, et des résistances de 0 Ω (shunt) à plusieurs kΩ.""",
                """Electronics uses very small and very large numbers.

- 1 A = 1000 mA (milliampere)
- 1 mA = 1000 µA
- 1 kΩ = 1000 Ω
- 1 MΩ = 1,000,000 Ω
- 1 V = 1000 mV

Scientific notation avoids zeros: 0.01 A = 1 × 10⁻² A = 10 mA.

On a GPU you will often see 12 V, 1.8 V, 0.9 V, and resistors from 0 Ω (shunt) to several kΩ.""",
            ),
            exercise(
                [
                    num("r02e1", "0,5 A = combien de mA ?", "0.5 A = how many mA?", 500, "mA", "0,5 × 1000 = 500 mA.", "0.5 × 1000 = 500 mA."),
                    num("r02e2", "2,2 kΩ = combien d'ohms ?", "2.2 kΩ = how many ohms?", 2200, "Ω", "2,2 × 1000 = 2200 Ω.", "2.2 × 1000 = 2200 Ω."),
                    num("r02e3", "3300 mV = combien de volts ?", "3300 mV = how many volts?", 3.3, "V", "3300 / 1000 = 3,3 V. C'est un rail classique.", "3300 / 1000 = 3.3 V. A classic rail."),
                ]
            ),
            recap("k = ×1000. m = ÷1000. Convertis toujours avant de calculer.", "k = ×1000. m = ÷1000. Always convert before calculating."),
        ],
    )
)

LESSONS.append(
    lesson(
        id="r03",
        track="remedial",
        order=3,
        month=0,
        day=3,
        title=L("Lire une formule chimique", "Reading a chemical formula"),
        summary=L("H2O, O2, Sn, Pb : lire les symboles sans paniquer.", "H2O, O2, Sn, Pb: read symbols without panic."),
        qcm=[
            qcm(
                "r03q1",
                "1 kΩ vaut…",
                "1 kΩ equals…",
                [("1 Ω", "1 Ω"), ("1000 Ω", "1000 Ω"), ("0,001 Ω", "0.001 Ω")],
                1,
                "kilo = 1000.",
                "kilo = 1000.",
            )
        ],
        sections=[
            theory(
                "Cours magistral",
                "Lecture",
                """Une formule chimique dit quels atomes sont dans une substance, et combien.

- H = hydrogène, O = oxygène. H2O = 2 hydrogènes + 1 oxygène = eau.
- O2 = deux atomes d'oxygène collés = le gaz que tu respires.
- Sn = étain (stannum), le métal de la soudure.
- Pb = plomb (plumbum). L'ancienne soudure était souvent Sn-Pb.
- Cu = cuivre. Fe = fer.

Le petit chiffre en bas (indice) compte les atomes. H2O n'est pas H2 + O : c'est une molécule d'eau, avec des propriétés nouvelles.

Tu n'as pas à « comprendre toute la chimie ». Tu dois lire une étiquette de flux, de soudure, ou une fiche de sécurité.""",
                """A chemical formula says which atoms are in a substance, and how many.

- H = hydrogen, O = oxygen. H2O = 2 hydrogen + 1 oxygen = water.
- O2 = two oxygen atoms bonded = the gas you breathe.
- Sn = tin (stannum), the metal in solder.
- Pb = lead (plumbum). Older solder was often Sn-Pb.
- Cu = copper. Fe = iron.

The small number (subscript) counts atoms. H2O is not H2 + O: it is a water molecule with new properties.

You do not need all of chemistry. You need to read a flux label, a solder wire, or a safety sheet.""",
            ),
            exercise(
                [
                    choice(
                        "r03e1",
                        "H2O, c'est…",
                        "H2O is…",
                        [("de l'oxygène", "oxygen"), ("de l'eau", "water"), ("de l'étain", "tin")],
                        1,
                        "Deux H et un O.",
                        "Two H and one O.",
                    ),
                    choice(
                        "r03e2",
                        "Pb désigne…",
                        "Pb means…",
                        [("le plomb", "lead"), ("le plastique", "plastic"), ("le phosphore", "phosphorus")],
                        0,
                        "Plumbum = plomb. Toxique, surtout en fumée.",
                        "Plumbum = lead. Toxic, especially as fume.",
                    ),
                ]
            ),
            recap("Lis le symbole, puis l'indice. Sn = étain, Pb = plomb, Cu = cuivre.", "Read the symbol, then the subscript. Sn = tin, Pb = lead, Cu = copper."),
        ],
    )
)

LESSONS.append(
    lesson(
        id="r04",
        track="remedial",
        order=4,
        month=0,
        day=4,
        title=L("Équilibrer une équation simple", "Balancing a simple equation"),
        summary=L("Rien ne se perd : autant d'atomes à gauche qu'à droite.", "Nothing vanishes: same atom count on both sides."),
        qcm=[
            qcm(
                "r04q1",
                "Dans H2O, le 2 signifie…",
                "In H2O, the 2 means…",
                [("2 oxygènes", "2 oxygens"), ("2 hydrogènes", "2 hydrogens"), ("2 molécules", "2 molecules")],
                1,
                "L'indice porte sur l'atome juste avant.",
                "The subscript applies to the atom just before it.",
            )
        ],
        sections=[
            theory(
                "Cours magistral",
                "Lecture",
                """Une équation chimique raconte une transformation.

Exemple : hydrogène + oxygène → eau
H2 + O2 → H2O   (pas encore équilibrée)

À gauche : 2 H et 2 O. À droite : 2 H et 1 O. Il manque un oxygène à droite.

On ajuste les coefficients (les grands chiffres devant) :
2 H2 + O2 → 2 H2O

Maintenant : 4 H et 2 O de chaque côté.

Règle d'or : on ne change jamais les indices (H2O reste H2O). On change seulement les coefficients.

En réparation, l'oxydation du cuivre ressemble à : 2 Cu + O2 → 2 CuO. Le flux sert justement à nettoyer ces oxydes pour que la soudure accroche.""",
                """A chemical equation describes a change.

Example: hydrogen + oxygen → water
H2 + O2 → H2O   (not balanced yet)

Left: 2 H and 2 O. Right: 2 H and 1 O. One oxygen is missing on the right.

Adjust coefficients (big numbers in front):
2 H2 + O2 → 2 H2O

Now: 4 H and 2 O on each side.

Golden rule: never change subscripts (H2O stays H2O). Only change coefficients.

In repair, copper oxidation looks like: 2 Cu + O2 → 2 CuO. Flux exists to clean those oxides so solder can wet.""",
            ),
            exercise(
                [
                    choice(
                        "r04e1",
                        "Quelle équation est équilibrée ?",
                        "Which equation is balanced?",
                        [
                            ("H2 + O2 → H2O", "H2 + O2 → H2O"),
                            ("2 H2 + O2 → 2 H2O", "2 H2 + O2 → 2 H2O"),
                            ("H2 + O2 → 2 H2O", "H2 + O2 → 2 H2O"),
                        ],
                        1,
                        "4 H et 2 O de chaque côté.",
                        "4 H and 2 O on each side.",
                    ),
                    choice(
                        "r04e2",
                        "Pour équilibrer, on a le droit de…",
                        "To balance, you may…",
                        [
                            ("changer H2O en H2O2", "change H2O into H2O2"),
                            ("mettre un coefficient devant", "put a coefficient in front"),
                            ("effacer un oxygène", "delete an oxygen"),
                        ],
                        1,
                        "On ne change pas la formule d'une substance.",
                        "You do not change a substance's formula.",
                    ),
                ]
            ),
            recap("Compte les atomes. Ajuste les coefficients. Les indices restent.", "Count atoms. Adjust coefficients. Subscripts stay."),
        ],
    )
)

LESSONS.append(
    lesson(
        id="r05",
        track="remedial",
        order=5,
        month=0,
        day=5,
        title=L("Oxydation, flux, étain et plomb", "Oxidation, flux, tin and lead"),
        summary=L(
            "Pourquoi le flux existe, et pourquoi on ne respire pas la fumée de soudure.",
            "Why flux exists, and why you never breathe solder fume.",
        ),
        qcm=[
            qcm(
                "r05q1",
                "Équilibrer une équation, c'est…",
                "Balancing an equation means…",
                [
                    ("avoir le même nombre d'atomes des deux côtés", "having the same atom count on both sides"),
                    ("ajouter de l'eau", "adding water"),
                    ("changer H2O en HO", "changing H2O into HO"),
                ],
                0,
                "Conservation de la matière.",
                "Conservation of matter.",
            )
        ],
        sections=[
            theory(
                "Cours magistral",
                "Lecture",
                """L'oxygène de l'air attaque les métaux chauds : c'est l'oxydation. Le cuivre oxydé devient terne. La soudure n'aime pas ça : elle perle au lieu de s'étaler.

Le flux est une pâte ou un liquide qui :
1. enlève les oxydes,
2. protège le métal pendant la chauffe,
3. aide l'étain à « mouiller » les pads.

Sans flux, tu forces, tu chauffes trop, tu arraches des pads.

La soudure moderne sans plomb (souvent Sn-Ag-Cu, notée SAC) fond plus haut (~217 °C) que l'ancienne Sn-Pb (~183 °C). Le plomb rendait la soudure facile, mais Pb est toxique. Les fumées de flux irritent aussi les poumons.

Dans EastSideRepair tu apprends le geste sans respirer quoi que ce soit. En vrai atelier : aspiration, lunettes, jamais de visage au-dessus du fer.

Pourquoi ça compte pour un GPU : un BGA (la grosse puce) a des billes cachées dessous. Si l'oxydation ou un choc fissure une bille, la carte plante. D'où reflow / rebillard plus tard.""",
                """Oxygen in air attacks hot metals: that is oxidation. Oxidised copper looks dull. Solder hates that: it beads instead of spreading.

Flux is a paste or liquid that:
1. removes oxides,
2. shields the metal while heating,
3. helps tin wet the pads.

Without flux you force, overheat, and lift pads.

Modern lead-free solder (often Sn-Ag-Cu, marked SAC) melts higher (~217 °C) than old Sn-Pb (~183 °C). Lead made soldering easy, but Pb is toxic. Flux fumes also irritate lungs.

In EastSideRepair you learn the move without breathing anything. In a real shop: fume extraction, glasses, never put your face over the iron.

Why it matters on a GPU: a BGA (the big chip) has hidden balls underneath. If oxidation or a shock cracks a ball, the card crashes. Hence reflow / reball later.""",
            ),
            exercise(
                [
                    choice(
                        "r05e1",
                        "Le rôle principal du flux est de…",
                        "The main job of flux is to…",
                        [
                            ("refroidir la carte", "cool the board"),
                            ("nettoyer les oxydes et aider la soudure", "clean oxides and help solder wet"),
                            ("remplacer le multimètre", "replace the multimeter"),
                        ],
                        1,
                        "Pas de flux = soudure difficile et risque de pads arrachés.",
                        "No flux = hard joints and lifted-pad risk.",
                    ),
                    choice(
                        "r05e2",
                        "Pourquoi éviter la soudure au plomb et ses fumées ?",
                        "Why avoid lead solder and its fumes?",
                        [
                            ("le plomb est toxique", "lead is toxic"),
                            ("le plomb conduit trop bien", "lead conducts too well"),
                            ("le plomb est un isolant", "lead is an insulator"),
                        ],
                        0,
                        "Pb s'accumule dans le corps. On ne respire pas la fumée.",
                        "Pb builds up in the body. Do not breathe the fume.",
                    ),
                ]
            ),
            recap("Oxydation = métal + oxygène. Flux = nettoyage. Plomb = toxique. Toujours aspirer en vrai.", "Oxidation = metal + oxygen. Flux = cleaning. Lead = toxic. Always extract fumes in real life."),
        ],
    )
)

# --- Main days 1-10 ---
LESSONS.append(
    lesson(
        id="day-01",
        track="main",
        order=1,
        month=1,
        day=1,
        title=L("Jour 1 — Qu'est-ce que l'électricité ?", "Day 1 — What is electricity?"),
        summary=L("Tension, courant, résistance, loi d'Ohm, puissance. Pas de QCM aujourd'hui.", "Voltage, current, resistance, Ohm's law, power. No quiz today."),
        unlocks_cases=[],
        sections=[
            theory(
                "Partie 1 : Théorie (25 min)",
                "Part 1: Theory (25 min)",
                """Tout est fait d'atomes. Certains matériaux (cuivre, or) laissent de minuscules particules, les électrons, circuler facilement : ce sont des conducteurs. D'autres (plastique, caoutchouc) non : ce sont des isolants.

Imagine un circuit d'eau :
- Pression → Tension (la poussée), unité Volt, symbole V (en France on écrit souvent U)
- Débit d'eau → Courant (flux d'électrons), Ampère, A, symbole I
- Tuyau étroit → Résistance (opposition), Ohm, Ω, symbole R

• Tension (U ou V) : la « poussée » qui fait bouger les électrons. Une pile la fournit.
• Courant (I) : combien d'électrons passent par seconde.
• Résistance (R) : à quel point un composant freine le passage.

Le courant ne circule que dans une boucle fermée (circuit) : pile → fil → composant → fil → retour à la pile. Si la boucle est coupée, rien ne passe (circuit ouvert). Si le courant prend un raccourci sans quasiment aucune résistance, c'est un court-circuit, le problème n°1 que tu chercheras en réparation de GPU.

Loi d'Ohm, la formule la plus importante de l'électronique :
U = R × I    (en anglais V = I × R)

• Exemple : pile de 10 V, résistance de 5 Ω → I = U / R = 10 / 5 = 2 A
• Exemple : 2 A dans 3 Ω → U = 2 × 3 = 6 V""",
                """Everything is made of atoms. Some materials (copper, gold) let tiny particles called electrons move easily: they are conductors. Others (plastic, rubber) don't: they are insulators.

Think of a water pipe system:
- Pressure → Voltage (push), Volt, V
- Flow of water → Current (flow of electrons), Ampere, A, symbol I
- Narrow pipe → Resistance (opposition), Ohm, Ω, symbol R

• Voltage (V): the "push" that makes electrons move. A battery provides it.
• Current (I): how many electrons pass per second.
• Resistance (R): how much a component resists the flow.

Current only flows in a closed loop (circuit): battery → wire → component → wire → back to battery. If the loop is broken, nothing flows (open circuit). If the current takes a shortcut with almost no resistance, that's a short circuit, the #1 problem you'll hunt in GPU repair.

Ohm's law, the most important formula in electronics:
V = I × R

• Example: 10 V battery, 5 Ω resistor → I = V / R = 10 / 5 = 2 A
• Example: 2 A through 3 Ω → V = 2 × 3 = 6 V""",
            ),
            theory(
                "Partie 2 : Puissance (10 min)",
                "Part 2: Power (10 min)",
                """P = U × I (Watts). Un GPU en 12 V qui consomme 25 A = 300 W. C'est énorme en courant, d'où des circuits d'alimentation costauds qui tombent souvent en panne.""",
                """P = V × I (Watts). A GPU at 12 V drawing 25 A = 300 W. That's a lot of current, which is why GPU boards have big power circuits that fail often.""",
            ),
            interactive("ohm_sim", "Simulateur : joue avec U, R, I", "Simulator: play with V, R, I"),
            exercise(
                [
                    num("d1e1", "U = 12 V, R = 4 Ω → I = ?", "V = 12 V, R = 4 Ω → I = ?", 3, "A", "I = U/R = 12/4 = 3 A.", "I = V/R = 12/4 = 3 A."),
                    num("d1e2", "I = 0,5 A, R = 100 Ω → U = ?", "I = 0.5 A, R = 100 Ω → V = ?", 50, "V", "U = R×I = 100×0,5 = 50 V.", "V = R×I = 100×0.5 = 50 V."),
                    num("d1e3", "U = 5 V, I = 0,01 A → R = ?", "V = 5 V, I = 0.01 A → R = ?", 500, "Ω", "R = U/I = 5/0,01 = 500 Ω.", "R = V/I = 5/0.01 = 500 Ω."),
                    num("d1e4", "12 V et 10 A → combien de Watts ?", "12 V and 10 A → how many Watts?", 120, "W", "P = U×I = 12×10 = 120 W.", "P = V×I = 12×10 = 120 W."),
                    choice(
                        "d1e5",
                        "Pourquoi un court-circuit est-il dangereux ?",
                        "Why is a short circuit dangerous?",
                        [
                            (
                                "Résistance quasi nulle, donc courant énorme : chaleur, composants brûlés, incendie",
                                "Almost no resistance, so huge current: heat, burnt parts, fire",
                            ),
                            ("Parce que la tension disparaît pour toujours", "Because voltage vanishes forever"),
                            ("Parce que les isolants deviennent des piles", "Because insulators become batteries"),
                        ],
                        0,
                        "I = U/R avec R≈0 : le courant explose.",
                        "I = V/R with R≈0: current explodes.",
                    ),
                ]
            ),
            recap(
                "Écris à la main : les 3 grandeurs (U/V, I, R), leurs unités (V, A, Ω) et les 2 formules (U = R×I, P = U×I). Demain : QCM sur le jour 1, puis résistances en série et en parallèle.",
                "Write by hand: the 3 quantities (V, I, R), their units (V, A, Ω) and the 2 formulas (V = I×R, P = V×I). Tomorrow: quiz on Day 1, then resistors in series and parallel.",
            ),
        ],
    )
)

LESSONS.append(
    lesson(
        id="day-02",
        track="main",
        order=2,
        month=1,
        day=2,
        title=L("Jour 2 — Résistances en série et en parallèle", "Day 2 — Resistors in series and parallel"),
        summary=L("Additionner des résistances, et comprendre un pont diviseur.", "Add resistances, and meet the voltage divider."),
        qcm=[
            qcm("d2q1", "L'unité de la tension est…", "The unit of voltage is…", [("l'ampère", "ampere"), ("le volt", "volt"), ("l'ohm", "ohm")], 1, "Volt, symbole V ou U.", "Volt, symbol V."),
            qcm("d2q2", "U = R × I. Si R = 4 Ω et I = 3 A, U = ?", "V = R × I. If R = 4 Ω and I = 3 A, V = ?", [("7 V", "7 V"), ("12 V", "12 V"), ("1,3 V", "1.3 V")], 1, "4×3=12.", "4×3=12."),
            qcm("d2q3", "Un court-circuit, c'est…", "A short circuit is…", [("une boucle ouverte", "an open loop"), ("un raccourci presque sans résistance", "a shortcut with almost no resistance"), ("un isolant parfait", "a perfect insulator")], 1, "R≈0, I énorme.", "R≈0, huge I."),
            qcm("d2q4", "P = U × I. 12 V × 25 A = ?", "P = V × I. 12 V × 25 A = ?", [("37 W", "37 W"), ("300 W", "300 W"), ("2 W", "2 W")], 1, "300 W, ordre de grandeur d'un GPU.", "300 W, GPU territory."),
        ],
        sections=[
            theory(
                "Cours magistral",
                "Lecture",
                """Série : les résistances sont les unes derrière les autres, le même courant les traverse.
R_eq = R1 + R2 + R3
Exemple : 100 Ω + 220 Ω = 320 Ω.

Parallèle : les résistances sont côte à côte, la même tension est à leurs bornes.
1/R_eq = 1/R1 + 1/R2
Deux 100 Ω en parallèle = 50 Ω. La résistance équivalente est plus petite que la plus petite.

Pourquoi un GPU : beaucoup de condensateurs sont en parallèle sur un rail. S'ils sont bons, la résistance à la masse n'est pas nulle (sinon court-circuit). Un MOSFET en court-circuit met le rail presque à 0 Ω vers la masse.

Pont diviseur : deux résistances en série entre U et la masse. La tension du milieu vaut U × R2 / (R1+R2). On s'en sert pour fabriquer des petites tensions de référence.""",
                """Series: resistors sit one after another, same current through each.
R_eq = R1 + R2 + R3
Example: 100 Ω + 220 Ω = 320 Ω.

Parallel: resistors sit side by side, same voltage across each.
1/R_eq = 1/R1 + 1/R2
Two 100 Ω in parallel = 50 Ω. Equivalent resistance is smaller than the smallest one.

Why a GPU: many capacitors sit in parallel on a rail. If they are healthy, resistance to ground is not zero (otherwise a short). A shorted MOSFET puts the rail almost at 0 Ω to ground.

Voltage divider: two resistors in series between V and ground. The middle voltage is V × R2 / (R1+R2). Used to make small reference voltages.""",
            ),
            interactive("ohm_sim", "Vérifie U = R×I avec le simulateur", "Check V = R×I with the simulator"),
            exercise(
                [
                    num("d2e1", "Série : 47 Ω + 53 Ω = ?", "Series: 47 Ω + 53 Ω = ?", 100, "Ω", "On additionne.", "Just add."),
                    num("d2e2", "Parallèle : deux 220 Ω → R_eq = ?", "Parallel: two 220 Ω → R_eq = ?", 110, "Ω", "Moitié, car identiques.", "Half, because equal."),
                    num("d2e3", "Diviseur : 12 V, R1=R2=1 kΩ. Tension au milieu ?", "Divider: 12 V, R1=R2=1 kΩ. Mid voltage?", 6, "V", "Moitié de 12 V.", "Half of 12 V."),
                    choice(
                        "d2e4",
                        "Sur un rail GPU, 0,3 Ω vers la masse évoque surtout…",
                        "On a GPU rail, 0.3 Ω to ground mostly suggests…",
                        [("un rail sain", "a healthy rail"), ("un court-circuit", "a short circuit"), ("un circuit ouvert", "an open circuit")],
                        1,
                        "Un rail sain se mesure souvent en dizaines ou centaines d'ohms (selon la carte, toujours comparer).",
                        "A healthy rail often reads tens or hundreds of ohms (always compare with a known-good board).",
                    ),
                ]
            ),
            recap("Série : on additionne. Parallèle : ça baisse. Court-circuit rail : quasi 0 Ω à la masse.", "Series: add. Parallel: goes down. Rail short: almost 0 Ω to ground."),
        ],
    )
)

LESSONS.append(
    lesson(
        id="day-03",
        track="main",
        order=3,
        month=1,
        day=3,
        title=L("Jour 3 — Le multimètre", "Day 3 — The multimeter"),
        summary=L("Tension, résistance, continuité, mode diode. L'outil n°1.", "Voltage, resistance, continuity, diode mode. Tool #1."),
        unlocks_cases=["case-01-12v-mosfet"],
        qcm=[
            qcm("d3q1", "Deux résistances en série : R_eq est…", "Two resistors in series: R_eq is…", [("la somme", "the sum"), ("la moitié", "half"), ("zéro", "zero")], 0, "Série = addition.", "Series = add."),
            qcm("d3q2", "Deux 100 Ω en parallèle donnent…", "Two 100 Ω in parallel give…", [("200 Ω", "200 Ω"), ("50 Ω", "50 Ω"), ("100 Ω", "100 Ω")], 1, "Identiques → moitié.", "Equal → half."),
            qcm("d3q3", "0,2 Ω sur un rail 12 V, carte hors tension, c'est…", "0.2 Ω on a 12 V rail, board unpowered, is…", [("normal", "normal"), ("suspect / court", "suspect / short"), ("un circuit ouvert", "an open")], 1, "Trop bas.", "Too low."),
        ],
        sections=[
            theory(
                "Cours magistral",
                "Lecture",
                """Le multimètre mesure. Trois usages de départ :

1. Tension (V, DC) : pointes en parallèle, carte alimentée. Noir = masse. Rouge = le rail.
2. Résistance (Ω) : carte HORS tension, condensateurs un peu déchargés. Noir à la masse, rouge sur le rail. Tu cherches un court.
3. Continuité : bip si R est très faible. Pratique pour un fusible ou un 8-pin brûlé.
4. Mode diode : le multimètre pousse un petit courant et affiche la tension de seuil. Une jonction silicium donne souvent 0,4 à 0,7 V. Un court affiche ~0,000 V. OL = bloqué dans ce sens.

Règles d'or :
- Jamais de résistance sur une carte alimentée.
- Commence par le calibre le plus grand si tu doutes.
- Compare toujours avec une carte saine ou un boardview : une valeur « basse » n'est pas toujours un court (certains rails VCORE sont naturellement bas).
- Pointe rouge / noire : en mode diode, le sens compte.""",
                """The multimeter measures. Four starter uses:

1. Voltage (V, DC): probes in parallel, board powered. Black = ground. Red = the rail.
2. Resistance (Ω): board UNPOWERED, capacitors somewhat discharged. Black on ground, red on the rail. You hunt a short.
3. Continuity: beep if R is very low. Handy for a fuse or a burnt 8-pin.
4. Diode mode: the meter pushes a small current and shows the forward drop. A silicon junction often reads 0.4 to 0.7 V. A short reads ~0.000 V. OL = blocked that way.

Golden rules:
- Never measure resistance on a powered board.
- Start on a high range if unsure.
- Always compare with a healthy board or boardview: a "low" value is not always a short (some VCORE rails are naturally low).
- Red / black probes: in diode mode, direction matters.""",
            ),
            interactive("multimeter", "Multimètre virtuel d'entraînement", "Virtual trainer multimeter"),
            exercise(
                [
                    choice(
                        "d3e1",
                        "Pour chercher un court sur le 12 V, la carte doit être…",
                        "To hunt a 12 V short, the board must be…",
                        [("allumée en jeu", "running a game"), ("hors tension", "unpowered"), ("sous 24 V", "at 24 V")],
                        1,
                        "Résistance = hors tension.",
                        "Resistance = unpowered.",
                    ),
                    choice(
                        "d3e2",
                        "En mode diode, 0,002 V entre un rail et la masse indique souvent…",
                        "In diode mode, 0.002 V between a rail and ground often means…",
                        [("une diode saine", "a healthy diode"), ("un court", "a short"), ("un condensateur neuf", "a new capacitor")],
                        1,
                        "Chute quasi nulle = passage direct.",
                        "Near-zero drop = straight through.",
                    ),
                    choice(
                        "d3e3",
                        "La pointe noire va en général…",
                        "The black probe usually goes…",
                        [("sur le 12 V", "on 12 V"), ("à la masse (GND)", "to ground (GND)"), ("dans la prise HDMI", "in the HDMI port")],
                        1,
                        "Noir = COM = masse.",
                        "Black = COM = ground.",
                    ),
                ]
            ),
            recap("Ω hors tension. V sous tension. Diode : 0 V = court, 0,5 V = jonction, OL = ouvert.", "Ω unpowered. V powered. Diode: 0 V = short, 0.5 V = junction, OL = open."),
        ],
    )
)

# Days 4-10
day_specs = [
    dict(
        id="day-04",
        order=4,
        day=4,
        title=L("Jour 4 — Puissance, chaleur, et pourquoi ça brûle", "Day 4 — Power, heat, and why things burn"),
        summary=L("P = U×I, échauffement, fusibles, et injection prudente.", "P = V×I, heating, fuses, and careful injection."),
        qcm=[
            qcm("d4q1", "On mesure une résistance…", "You measure resistance…", [("carte allumée", "board on"), ("carte hors tension", "board off"), ("sous 230 V", "at 230 V")], 1, "Hors tension.", "Unpowered."),
            qcm("d4q2", "Mode diode, 0,55 V, c'est souvent…", "Diode mode, 0.55 V, is often…", [("un court", "a short"), ("une jonction silicium", "a silicon junction"), ("un fil coupé", "a cut wire")], 1, "Seuil typique.", "Typical drop."),
        ],
        theory_fr="""La puissance P = U × I dit combien d'énergie devient chaleur chaque seconde.

Une résistance de 10 Ω sous 12 V : I = 1,2 A, P = 14,4 W. Ça chauffe fort.
La même sous 1,2 V : P = 0,144 W. Presque rien.

Un court-circuit sur 12 V avec une alim costaud : le courant n'est limité que par les pistes et les câbles. D'où l'injection : on utilise une alimentation de labo, tension juste (souvent 1 V pour trouver un court, ou 12 V), et une limite de courant basse (0,5–2 A). Le composant en court chauffe, la caméra thermique le voit, et on n'incendie pas la carte.

Un fusible ou une résistance shunt existe pour ouvrir le circuit quand I devient trop grand. Sur certaines GPU, le 8-pin ou un MOSFET d'entrée joue ce rôle malgré lui… en brûlant.""",
        theory_en="""Power P = V × I tells how much energy becomes heat each second.

A 10 Ω resistor at 12 V: I = 1.2 A, P = 14.4 W. That gets hot.
The same at 1.2 V: P = 0.144 W. Almost nothing.

A short on 12 V with a strong PSU: current is limited only by traces and cables. Hence injection: a bench supply, a sensible voltage (often 1 V to find a short, or 12 V), and a low current limit (0.5–2 A). The shorted part heats up, the thermal camera sees it, and you do not set the board on fire.

A fuse or shunt resistor opens the circuit when I gets too large. On some GPUs the 8-pin or an input MOSFET does that job by accident… by burning.""",
        items=[
            num("d4e1", "5 V et 2 A → P = ?", "5 V and 2 A → P = ?", 10, "W", "P=U×I=10 W.", "P=V×I=10 W."),
            num("d4e2", "12 V, R=6 Ω → P = ?", "12 V, R=6 Ω → P = ?", 24, "W", "I=2 A, P=24 W.", "I=2 A, P=24 W."),
            choice("d4e3", "Pour trouver un court sans cramer la carte, on…", "To find a short without burning the board, you…", [("injectes 12 V sans limite", "inject 12 V with no limit"), ("limites le courant et regardes la chaleur", "limit current and watch heat"), ("tapes la carte", "hit the board")], 1, "Injection limitée + thermique.", "Limited injection + thermal."),
        ],
        recap_fr="P = U×I. Plus I est grand, plus ça chauffe. Injection = tension + limite de courant.",
        recap_en="P = V×I. Larger I means more heat. Injection = voltage + current limit.",
        unlocks=["case-02-vram-cap"],
    ),
    dict(
        id="day-05",
        order=5,
        day=5,
        month=2,
        title=L("Jour 5 — Les condensateurs", "Day 5 — Capacitors"),
        summary=L("Stocker une charge, filtrer un rail, reconnaître un condo en court.", "Store charge, filter a rail, spot a shorted cap."),
        qcm=[
            qcm("d5q1", "P = U × I. 12 V × 2 A = ?", "P = V × I. 12 V × 2 A = ?", [("6 W", "6 W"), ("24 W", "24 W"), ("14 W", "14 W")], 1, "24 W.", "24 W."),
            qcm("d5q2", "L'injection sert à…", "Injection is used to…", [("trouver un court par la chaleur", "find a short by heat"), ("programmer le BIOS", "program the BIOS"), ("nettoyer le flux", "clean flux")], 0, "Le court chauffe.", "The short heats up."),
        ],
        theory_fr="""Un condensateur (condo) stocke de l'énergie dans un champ électrique. Unité : farad (F), en pratique µF, nF, pF.

Il bloque le continu une fois chargé, et laisse passer les variations rapides. Sur un GPU, des dizaines de condos en parallèle « lissent » chaque rail : le VRM fournit, les condos encaissent les pics du GPU.

Marquages : 16V, 100 µF, polarité (+/−) sur les chimiques. Les MLCC céramiques n'ont souvent pas de polarité.

Pannes typiques :
- condo chimique gonflé ou qui fuit,
- MLCC fissuré (choc, flexion de la carte) qui se met en COURT : le rail tombe à ~0 Ω. C'est un grand classique VRAM / 1,8 V / 12 V.

Mesure : hors tension, résistance du rail à la masse. Si court, on peut injecter 1 V et chercher le condo qui chauffe. On le retire, on remesure : si le court disparaît, c'était lui.""",
        theory_en="""A capacitor stores energy in an electric field. Unit: farad (F), in practice µF, nF, pF.

Once charged it blocks DC, and it passes fast changes. On a GPU, dozens of capacitors in parallel smooth each rail: the VRM supplies, the caps absorb GPU spikes.

Markings: 16V, 100 µF, polarity (+/−) on electrolytics. Ceramic MLCCs often have no polarity.

Typical faults:
- swollen or leaking electrolytic,
- cracked MLCC (shock, board flex) that goes SHORT: the rail drops to ~0 Ω. A classic on VRAM / 1.8 V / 12 V.

Measure: unpowered, rail resistance to ground. If shorted, inject 1 V and find the cap that heats. Remove it, measure again: if the short is gone, that was the one.""",
        items=[
            choice("d5e1", "Un MLCC fissuré provoque souvent…", "A cracked MLCC often causes…", [("un court sur le rail", "a short on the rail"), ("une hausse de FPS", "higher FPS"), ("un BIOS neuf", "a new BIOS")], 0, "Court classique.", "Classic short."),
            choice("d5e2", "L'unité de capacité est…", "The unit of capacitance is…", [("le henry", "henry"), ("le farad", "farad"), ("le tesla", "tesla")], 1, "Farad.", "Farad."),
            num("d5e3", "1000 nF = combien de µF ?", "1000 nF = how many µF?", 1, "µF", "1000 nF = 1 µF.", "1000 nF = 1 µF."),
        ],
        recap_fr="Condo = réservoir. MLCC fissuré = court possible. Toujours remesurer après retrait.",
        recap_en="Cap = tank. Cracked MLCC = possible short. Always remeasure after removal.",
        unlocks=["case-03-pwm-dead"],
        widget="multimeter",
    ),
    dict(
        id="day-06",
        order=6,
        day=6,
        month=2,
        title=L("Jour 6 — Charge, décharge, et rails GPU", "Day 6 — Charge, discharge, and GPU rails"),
        summary=L("Pourquoi un rail met du temps à monter, et pourquoi on décharge avant de mesurer.", "Why a rail takes time to rise, and why you discharge before measuring."),
        qcm=[
            qcm("d6q1", "Un condensateur fissuré peut…", "A cracked capacitor can…", [("mettre un rail en court", "short a rail"), ("augmenter la VRAM", "increase VRAM"), ("créer un BIOS", "create a BIOS")], 0, "Court MLCC.", "MLCC short."),
            qcm("d6q2", "1 µF = ?", "1 µF = ?", [("1000 nF", "1000 nF"), ("1 nF", "1 nF"), ("1 F", "1 F")], 0, "1 µF = 1000 nF.", "1 µF = 1000 nF."),
        ],
        theory_fr="""À la mise sous tension, les condos se chargent. Le courant d'appel peut être grand une fraction de seconde, puis le rail se stabilise.

À l'extinction, ils se déchargent à travers les circuits. Si tu mesures une résistance juste après avoir débranché, tu peux lire n'importe quoi : le condo se comporte encore comme une petite pile.

Attends, ou décharge prudemment (résistance de bleed déjà présente sur beaucoup de cartes).

Constante de temps τ = R × C. Grand R ou grand C = charge lente.

Sur GPU : 12 V d'entrée, puis rails 5 V, 3,3 V, 1,8 V, VRAM, VCORE (~0,8–1,1 V). Chaque rail a ses condos. Un condo en court sur 1,8 V empêche souvent toute la séquence de démarrage : la carte « ne fait rien ».""",
        theory_en="""At power-on, capacitors charge. Inrush current can be large for a split second, then the rail settles.

At power-off they discharge through the circuits. If you measure resistance right after unplugging, you can read nonsense: the cap still acts like a small battery.

Wait, or discharge carefully (many boards already have bleed resistors).

Time constant τ = R × C. Large R or large C = slow charge.

On a GPU: 12 V input, then 5 V, 3.3 V, 1.8 V, VRAM, VCORE (~0.8–1.1 V). Each rail has its caps. A shorted cap on 1.8 V often stops the whole power sequence: the card "does nothing".""",
        items=[
            choice("d6e1", "Juste après débranchement, une mesure Ω peut être fausse parce que…", "Right after unplug, an Ω reading can be wrong because…", [("les condos sont encore chargés", "caps are still charged"), ("le GPU rêve", "the GPU is dreaming"), ("l'air est trop sec", "air is too dry")], 0, "Décharge d'abord.", "Discharge first."),
            choice("d6e2", "VCORE est typiquement…", "VCORE is typically…", [("autour de 1 V", "around 1 V"), ("autour de 230 V", "around 230 V"), ("autour de 48 V", "around 48 V")], 0, "Souvent 0,8–1,1 V.", "Often 0.8–1.1 V."),
        ],
        recap_fr="Charge/décharge : attendre. Rails GPU : 12 → 5 → 3,3 → 1,8 → VCORE/VRAM.",
        recap_en="Charge/discharge: wait. GPU rails: 12 → 5 → 3.3 → 1.8 → VCORE/VRAM.",
        unlocks=[],
    ),
    dict(
        id="day-07",
        order=7,
        day=7,
        month=2,
        title=L("Jour 7 — Les bobines (inductances)", "Day 7 — Inductors (coils)"),
        summary=L("La bobine du VRM, le sifflement, et le rôle dans un buck.", "The VRM coil, coil whine, and the role inside a buck."),
        qcm=[
            qcm("d7q1", "VCORE est de l'ordre de…", "VCORE is on the order of…", [("1 V", "1 V"), ("19 V", "19 V"), ("230 V", "230 V")], 0, "~1 V.", "~1 V."),
            qcm("d7q2", "Avant une mesure de résistance, on…", "Before a resistance measurement, you…", [("décharges / attends", "discharge / wait"), ("lances un benchmark", "run a benchmark"), ("montes à 24 V", "raise to 24 V")], 0, "Condos chargés = mesure fausse.", "Charged caps = wrong reading."),
        ],
        theory_fr="""Une bobine (inductance) stocke de l'énergie dans un champ magnétique. Unité : henry (H), en pratique µH.

Elle s'oppose aux variations rapides du courant. Dans un convertisseur buck (on verra au mois 4), le MOSFET hache le 12 V, la bobine lisse ce hachage, les condos finissent le travail. Résultat : 1 V propre pour le GPU.

Visuellement : cubes gris ou noirs près des phases VRM, parfois marqués R47 (0,47 µH) etc.

Pannes : bobine fissurée, soudure cassée, ou plus rarement court interne. Un sifflement (coil whine) est souvent normal à forte charge ; un sifflement + rail absent ne l'est pas.

Mesure Ω d'une bobine saine : très faible (presque un fil). Ça ne veut PAS dire court-circuit du rail : tu dois mesurer le rail par rapport à la masse, pas les deux bouts de la bobine entre eux seulement.""",
        theory_en="""An inductor stores energy in a magnetic field. Unit: henry (H), in practice µH.

It opposes fast current changes. In a buck converter (month 4), the MOSFET chops 12 V, the coil smooths that chopping, capacitors finish the job. Result: clean ~1 V for the GPU.

Look: grey or black cubes near VRM phases, sometimes marked R47 (0.47 µH) etc.

Faults: cracked coil, cracked joint, or rarely an internal short. Coil whine is often normal at high load; whine + missing rail is not.

Ω across a healthy coil: very low (almost a wire). That does NOT mean the rail is shorted: measure the rail to ground, not only both ends of the coil.""",
        items=[
            choice("d7e1", "L'unité d'inductance est…", "The unit of inductance is…", [("le farad", "farad"), ("le henry", "henry"), ("le watt", "watt")], 1, "Henry.", "Henry."),
            choice("d7e2", "Dans un buck, la bobine sert surtout à…", "In a buck, the coil mainly…", [("lisser le courant haché", "smooth the chopped current"), ("stocker le BIOS", "store the BIOS"), ("isoler le HDMI", "isolate HDMI")], 0, "Filtre avec les condos.", "Filters with the caps."),
        ],
        recap_fr="Bobine = inertie du courant. Buck = MOSFET + bobine + condos. Ω faible aux bornes d'une bobine = normal.",
        recap_en="Coil = current inertia. Buck = MOSFET + coil + caps. Low Ω across a coil = normal.",
        unlocks=[],
    ),
    dict(
        id="day-08",
        order=8,
        day=8,
        month=3,
        title=L("Jour 8 — Diodes et mode diode", "Day 8 — Diodes and diode mode"),
        summary=L("Le courant dans un seul sens, 0,5 V, et le diagnostic GPU.", "Current one way, 0.5 V, and GPU diagnosis."),
        qcm=[
            qcm("d8q1", "Une bobine se mesure en…", "An inductor is measured in…", [("henry", "henry"), ("farad", "farad"), ("ohm uniquement", "ohm only")], 0, "Henry.", "Henry."),
            qcm("d8q2", "Mesurer 0,1 Ω aux bornes d'une bobine VRM…", "Measuring 0.1 Ω across a VRM coil…", [("prouve un court du rail", "proves a rail short"), ("est souvent normal", "is often normal"), ("prouve un BIOS mort", "proves a dead BIOS")], 1, "La bobine est presque un fil.", "The coil is almost a wire."),
        ],
        theory_fr="""Une diode laisse passer le courant dans un sens (anode → cathode) et le bloque dans l'autre. Seuil silicium ~0,6–0,7 V, Schottky ~0,3 V.

Symbole : triangle + barre. La barre est la cathode (souvent marquée d'un trait sur le boîtier).

Mode diode du multimètre :
- pointe rouge sur anode, noire sur cathode → ~0,5 V
- inverse → OL
- 0,000 V dans les deux sens → court
- OL dans les deux sens → diode ouverte (coupée)

Sur GPU, le mode diode sert aussi hors des diodes : on compare la « signature » d'un rail à la masse. Ce n'est pas une vraie diode, mais la carte de jonctions (MOSFET, GPU) donne une valeur reproductible. Une valeur très différente d'une carte saine = piste à suivre.

LED = diode qui émet de la lumière. Une LED d'activité ou de debug peut t'aider, mais le multimètre reste le juge.""",
        theory_en="""A diode lets current through one way (anode → cathode) and blocks the other. Silicon drop ~0.6–0.7 V, Schottky ~0.3 V.

Symbol: triangle + bar. The bar is the cathode (often a stripe on the package).

Meter diode mode:
- red on anode, black on cathode → ~0.5 V
- reverse → OL
- 0.000 V both ways → short
- OL both ways → open diode

On a GPU, diode mode is also used beyond diodes: you compare a rail's "signature" to ground. It is not a real diode, but the board's junctions (MOSFETs, GPU) give a repeatable value. A value very different from a healthy board is a lead.

LED = diode that emits light. An activity or debug LED can help, but the meter is still the judge.""",
        items=[
            choice("d8e1", "Diode saine, sens passant, on lit environ…", "Healthy diode, forward, you read about…", [("0,5 V", "0.5 V"), ("12 V", "12 V"), ("0 Ω exactement", "exactly 0 Ω")], 0, "Seuil.", "Forward drop."),
            choice("d8e2", "0,000 V dans les deux sens =", "0.000 V both ways =", [("diode parfaite", "perfect diode"), ("court", "short"), ("circuit ouvert", "open")], 1, "Court.", "Short."),
            choice("d8e3", "La cathode est souvent marquée par…", "The cathode is often marked by…", [("un trait", "a stripe"), ("un logo Windows", "a Windows logo"), ("rien, au hasard", "nothing, randomly")], 0, "Trait = cathode.", "Stripe = cathode."),
        ],
        recap_fr="Diode : un sens. 0 V = court. OL/OL = ouverte. Sur GPU, comparer les signatures.",
        recap_en="Diode: one way. 0 V = short. OL/OL = open. On a GPU, compare signatures.",
        unlocks=["case-04-die-crack"],
        widget="multimeter",
    ),
    dict(
        id="day-09",
        order=9,
        day=9,
        month=3,
        title=L("Jour 9 — Transistors : l'interrupteur commandé", "Day 9 — Transistors: the controlled switch"),
        summary=L("BJT en trois phrases, puis pourquoi le GPU préfère les MOSFET.", "BJT in three sentences, then why GPUs prefer MOSFETs."),
        qcm=[
            qcm("d9q1", "Une diode conduit surtout…", "A diode mainly conducts…", [("dans un sens", "one way"), ("dans les deux sens", "both ways"), ("jamais", "never")], 0, "Un sens.", "One way."),
            qcm("d9q2", "Mode diode 0 V / 0 V =", "Diode mode 0 V / 0 V =", [("court", "short"), ("LED", "LED"), ("bobine", "coil")], 0, "Court.", "Short."),
        ],
        theory_fr="""Un transistor est un interrupteur (ou un ampli) commandé par une petite grandeur.

BJT (bipolaire) : trois pattes Base, Collecteur, Émetteur. Un petit courant de base autorise un plus grand courant collecteur-émetteur. On en trouve encore en petits signaux, rarement comme interrupteur de puissance GPU.

Idée clé : on ne « crée » pas d'énergie. On commande un passage.

Sur une carte mère / GPU, les transistors de puissance sont presque toujours des MOSFET (jour 10). Si un MOSFET d'entrée 12 V claque en court, le rail 12 V tombe à la masse : court franc, alim PC qui coupe, ou 8-pin qui chauffe.

Diagnostic simple : hors tension, résistance 12 V → masse. Si ~0 Ω, cherche le MOSFET d'entrée, les condos, ou un étage VRM en court.""",
        theory_en="""A transistor is a switch (or amplifier) controlled by a small quantity.

BJT (bipolar): three legs Base, Collector, Emitter. A small base current allows a larger collector-emitter current. Still found in small-signal spots, rarely as a GPU power switch.

Key idea: you do not create energy. You control a path.

On a motherboard / GPU, power transistors are almost always MOSFETs (day 10). If a 12 V input MOSFET fails short, the 12 V rail falls to ground: hard short, PC PSU that clicks off, or a hot 8-pin.

Simple diagnosis: unpowered, 12 V to ground resistance. If ~0 Ω, hunt the input MOSFET, the caps, or a shorted VRM stage.""",
        items=[
            choice("d9e1", "Un transistor sert surtout à…", "A transistor mainly…", [("commander un courant", "control a current"), ("stocker le BIOS", "store BIOS"), ("isoler le plastique", "insulate plastic")], 0, "Interrupteur / ampli.", "Switch / amp."),
            choice("d9e2", "MOSFET d'entrée 12 V en court →", "Shorted 12 V input MOSFET →", [("12 V à la masse", "12 V to ground"), ("plus de VRAM", "more VRAM"), ("HDMI en 8K", "HDMI at 8K")], 0, "Court d'entrée classique.", "Classic input short."),
        ],
        recap_fr="Transistor = interrupteur commandé. Court 12 V : penser MOSFET d'entrée + condos.",
        recap_en="Transistor = controlled switch. 12 V short: think input MOSFET + caps.",
        unlocks=["case-05-bios"],
    ),
    dict(
        id="day-10",
        order=10,
        day=10,
        month=3,
        title=L("Jour 10 — MOSFET, high-side, low-side", "Day 10 — MOSFETs, high-side, low-side"),
        summary=L("Grille, drain, source, et le duo du VRM.", "Gate, drain, source, and the VRM pair."),
        qcm=[
            qcm("d10q1", "Un transistor commande…", "A transistor controls…", [("un courant", "a current"), ("la date", "the date"), ("le HDMI seulement", "HDMI only")], 0, "Oui.", "Yes."),
            qcm("d10q2", "Court 12 V vers masse : suspect n°1 souvent…", "12 V to ground short: frequent suspect #1…", [("le MOSFET d'entrée", "the input MOSFET"), ("le logo RGB", "the RGB logo"), ("le pad thermique", "the thermal pad")], 0, "Étage d'entrée.", "Input stage."),
        ],
        theory_fr="""MOSFET : Gate (grille), Drain, Source. La grille est isolée : on la commande en tension, presque sans courant continu.

- N-MOSFET : grille positive par rapport à la source → il conduit.
- En VRM GPU, chaque phase a souvent un high-side (vers 12 V) et un low-side (vers la masse). Le contrôleur PWM les alterne. La bobine + condos fabriquent VCORE.

Pannes classiques :
- high-side en court : 12 V fuit vers la phase, parfois vers VCORE (danger : on peut tuer le GPU en 1 V avec du 12 V),
- low-side en court : la phase / le rail tombe à la masse,
- grille morte : plus de commutation, rail absent, pas forcément de court.

Mesures : Ω et diode sur drain-source, comparer les phases entre elles. Une phase « différente » des autres est suspecte.

Chaleur : un MOSFET qui commute mal chauffe. Caméra thermique sous injection limitée.

Remplacement : flux, air chaud contrôlé, même référence ou équivalent, vérifier le sens, remesurer avant de remettre 12 V.""",
        theory_en="""MOSFET: Gate, Drain, Source. The gate is insulated: you drive it with voltage, almost no DC current.

- N-MOSFET: gate positive vs source → it conducts.
- In a GPU VRM, each phase often has a high-side (to 12 V) and a low-side (to ground). The PWM controller alternates them. Coil + caps make VCORE.

Classic faults:
- shorted high-side: 12 V leaks into the phase, sometimes into VCORE (danger: 12 V on a 1 V GPU can kill it),
- shorted low-side: the phase / rail falls to ground,
- dead gate: no switching, missing rail, not always a short.

Measures: Ω and diode on drain-source, compare phases with each other. One phase that differs is suspect.

Heat: a MOSFET that switches badly gets hot. Thermal camera under limited injection.

Replacement: flux, controlled hot air, same part or equivalent, check orientation, remeasure before putting 12 V back.""",
        items=[
            choice("d10e1", "Les trois pattes d'un MOSFET sont…", "The three MOSFET legs are…", [("Gate, Drain, Source", "Gate, Drain, Source"), ("Base, Collecteur, Émetteur", "Base, Collector, Emitter"), ("Anode, Cathode, Grille", "Anode, Cathode, Gate")], 0, "G D S.", "G D S."),
            choice("d10e2", "High-side en court peut envoyer 12 V vers…", "A shorted high-side can send 12 V toward…", [("VCORE / le GPU", "VCORE / the GPU"), ("uniquement le HDMI", "HDMI only"), ("le ventilateur RGB", "the RGB fan")], 0, "Danger pour le die.", "Danger for the die."),
            choice("d10e3", "Avant de remettre 12 V après remplacement…", "Before putting 12 V back after replacement…", [("on remesure le rail", "remeasure the rail"), ("on prie", "pray"), ("on monte à 20 V", "raise to 20 V")], 0, "Mesure d'abord.", "Measure first."),
        ],
        recap_fr="MOSFET = G/D/S. VRM = high-side + low-side + bobine. Comparer les phases. Remesurer avant 12 V.",
        recap_en="MOSFET = G/D/S. VRM = high-side + low-side + coil. Compare phases. Remeasure before 12 V.",
        unlocks=["case-06-pcie-8pin", "case-07-memory"],
    ),
]

for spec in day_specs:
    month = spec.get("month", 1)
    sections = [
        theory("Cours magistral", "Lecture", spec["theory_fr"], spec["theory_en"]),
    ]
    if spec.get("widget"):
        sections.append(interactive(spec["widget"], "Atelier interactif", "Interactive bench"))
    elif spec["id"] in ("day-04", "day-10"):
        sections.append(interactive("ohm_sim", "Rappel simulateur Ohm", "Ohm simulator recap"))
    sections.append(exercise(spec["items"]))
    sections.append(recap(spec["recap_fr"], spec["recap_en"]))
    LESSONS.append(
        lesson(
            id=spec["id"],
            track="main",
            order=spec["order"],
            month=month,
            day=spec["day"],
            title=spec["title"],
            summary=spec["summary"],
            qcm=spec["qcm"],
            sections=sections,
            unlocks_cases=spec.get("unlocks", []),
        )
    )

# Stubs for the rest of the plan
STUBS = [
    (11, 1, 11, "Jour 11 — S'entraîner au multimètre", "Day 11 — Multimeter drills"),
    (12, 1, 12, "Jour 12 — Révisions mois 1", "Day 12 — Month 1 review"),
    (13, 2, 1, "Mois 2 — Résistances CMS et codes", "Month 2 — SMD resistors and codes"),
    (14, 2, 8, "Mois 2 — Condensateurs en pratique", "Month 2 — Capacitors in practice"),
    (15, 2, 15, "Mois 2 — Bobines et filtres", "Month 2 — Coils and filters"),
    (16, 3, 1, "Mois 3 — Diodes de protection", "Month 3 — Protection diodes"),
    (17, 3, 10, "Mois 3 — MOSFET en panne", "Month 3 — Failed MOSFETs"),
    (18, 4, 1, "Mois 4 — Alimentations linéaires vs découpage", "Month 4 — Linear vs switching supplies"),
    (19, 4, 10, "Mois 4 — Convertisseur buck GPU", "Month 4 — GPU buck converter"),
    (20, 4, 20, "Mois 4 — Séquence d'allumage des rails", "Month 4 — Rail power sequence"),
    (21, 5, 1, "Mois 5 — Lire un schéma", "Month 5 — Reading a schematic"),
    (22, 5, 10, "Mois 5 — Boardview et nets", "Month 5 — Boardview and nets"),
    (23, 6, 1, "Mois 6 — Fer à souder et CMS", "Month 6 — Iron and SMD"),
    (24, 6, 10, "Mois 6 — Station à air chaud", "Month 6 — Hot air station"),
    (25, 7, 1, "Mois 7 — Anatomie GPU : VRM", "Month 7 — GPU anatomy: VRM"),
    (26, 7, 10, "Mois 7 — PCIe, 8-pin, BIOS", "Month 7 — PCIe, 8-pin, BIOS"),
    (27, 8, 1, "Mois 8 — Mémoire GDDR et straps", "Month 8 — GDDR memory and straps"),
    (28, 8, 15, "Mois 8 — Die, substrat, BGA", "Month 8 — Die, substrate, BGA"),
    (29, 9, 1, "Mois 9 — Chasse au court-circuit", "Month 9 — Short-circuit hunt"),
    (30, 9, 10, "Mois 9 — Caméra thermique", "Month 9 — Thermal camera"),
    (31, 10, 1, "Mois 10 — Rails manquants", "Month 10 — Missing rails"),
    (32, 10, 15, "Mois 10 — Arbre de diagnostic", "Month 10 — Diagnosis tree"),
    (33, 11, 1, "Mois 11 — Premières vraies réparations", "Month 11 — First real repairs"),
    (34, 11, 15, "Mois 11 — Remplacer un MOSFET / condo", "Month 11 — Replace a MOSFET / cap"),
    (35, 12, 1, "Mois 12 — BGA et reflow", "Month 12 — BGA and reflow"),
    (36, 12, 15, "Mois 12 — Rebillage, bases", "Month 12 — Reballing basics"),
]

for order, month, day, fr, en in STUBS:
    LESSONS.append(
        lesson(
            id=f"stub-{order:02d}",
            track="main",
            order=order,
            month=month,
            day=day,
            stub=True,
            minutes=60,
            title=L(fr, en),
            summary=L(
                "Stub : le cours complet sera ajouté dans le fichier JSON de cette leçon.",
                "Stub: the full lesson will be added in this lesson's JSON file.",
            ),
            sections=[
                theory(
                    "À venir",
                    "Coming soon",
                    f"Cette leçon fait partie du plan 12 mois (mois {month}). Le contenu détaillé sera ajouté ici. En attendant, révise les jours 1 à 10 et entraîne-toi dans l'atelier.",
                    f"This lesson belongs to the 12-month plan (month {month}). Detailed content will be added here. Meanwhile, review days 1–10 and practise on the bench.",
                )
            ],
        )
    )


def part(pid, label, name_fr, name_en, side, x, y, kind, failed=False, vf="", vo="propre / clean"):
    return {
        "id": pid,
        "label": label,
        "name": L(name_fr, name_en),
        "side": side,
        "x": x,
        "y": y,
        "kind": kind,
        "failed": failed,
        "visual_fault": vf,
        "visual_ok": vo,
    }


def probe(target, mode, faulty, healthy):
    return {"target": target, "mode": mode, "faulty": faulty, "healthy": healthy}


def step(sid, action, target, fr, en, **kw):
    d = {"id": sid, "action": action, "target": target, "hint": L(fr, en)}
    d.update(kw)
    return d


CASES = []

CASES.append(
    {
        "id": "case-01-12v-mosfet",
        "gpu_id": "gtx1080",
        "title": L("GTX 1080 — court 12 V, MOSFET d'entrée", "GTX 1080 — 12 V short, input MOSFET"),
        "brief": L(
            "La carte fait disjoncter l'alim dès qu'on branche le 8-pin. Pas d'image. Tu es à l'établi, sans fumée.",
            "The card trips the PSU as soon as the 8-pin is plugged. No image. You are at the bench, no fumes.",
        ),
        "symptoms": L("Court franc sur le 12 V. Ventilos morts.", "Hard short on 12 V. Fans dead."),
        "difficulty": 1,
        "unlock_after": ["day-02"],
        "parts": [
            part("PCIE8", "8-pin", "Connecteur 8 broches", "8-pin connector", "front", 88, 18, "connector"),
            part("Q12", "Q12", "MOSFET d'entrée 12 V", "12 V input MOSFET", "front", 78, 28, "mosfet", True, "boîtier fendu / cracked package", "MOSFET neuf"),
            part("C12", "C12", "Condo 12 V", "12 V capacitor", "front", 70, 22, "cap"),
            part("VRM", "VRM", "Étage VRM", "VRM stage", "front", 48, 30, "vrm"),
            part("GPU", "GPU", "Die GPU", "GPU die", "front", 50, 55, "gpu"),
            part("MEM", "VRAM", "Mémoires", "Memory chips", "front", 32, 55, "vram"),
            part("BIOS", "BIOS", "Puce BIOS", "BIOS chip", "back", 22, 40, "bios"),
            part("GND", "GND", "Masse", "Ground", "front", 10, 80, "gnd"),
            part("R12", "12V", "Rail 12 V", "12 V rail", "front", 82, 40, "rail"),
        ],
        "probes": [
            probe("R12", "ohm", 0.2, 850),
            probe("Q12", "ohm", 0.3, 12000),
            probe("Q12", "diode", 0.002, 0.48),
            probe("C12", "ohm", 0.4, 900),
            probe("R12", "diode", 0.001, 0.42),
            probe("R12", "voltage", 0.0, 12.0),
            probe("VCORE", "voltage", 0.0, 1.0),
            probe("GPU", "ohm", 45, 45),
        ],
        "thermal_hot": ["Q12"],
        "steps": [
            step("s1", "ohm", "R12", "Mesure d'abord le 12 V vers la masse, carte hors tension.", "First measure 12 V to ground, board unpowered."),
            step("s2", "diode", "Q12", "Passe en mode diode sur Q12.", "Switch to diode mode on Q12."),
            step("s3", "bench_psu", "R12", "Injecte 1 V / 1 A max pour confirmer sans cramer.", "Inject 1 V / 1 A max to confirm without burning.",),
            step("s4", "thermal", "Q12", "La caméra doit montrer Q12 qui chauffe.", "The camera should show Q12 heating."),
            step("s5", "flux", "Q12", "Pose du flux sur Q12 avant de chauffer.", "Apply flux on Q12 before heating."),
            step("s6", "hot_air", "Q12", "Air chaud ~350 °C, flux 40. Trop chaud = pads morts.", "Hot air ~350 °C, flow 40. Too hot = dead pads.", need_flux=True, temp_min=320, temp_max=380, flow_min=30, flow_max=55),
            step("s7", "replace", "Q12", "Pose un MOSFET neuf, même brochage.", "Fit a new MOSFET, same pinout."),
            step("s8", "ohm", "R12", "Remesure le 12 V : le court doit avoir disparu.", "Remeasure 12 V: the short must be gone."),
        ],
        "tips": [
            L("Hors tension, 12 V à 0,2 Ω = court. Ne branche pas l'alim PC.", "Unpowered, 12 V at 0.2 Ω = short. Do not plug the PC PSU."),
            L("Q12 en diode à 0,00 V est le coupable probable.", "Q12 at 0.00 V in diode mode is the likely culprit."),
            L("Injection 1 V + caméra : le MOSFET claqué chauffe.", "1 V injection + camera: the failed MOSFET heats up."),
        ],
        "why": L(
            "Un MOSFET d'entrée claqué met le 12 V à la masse. L'alim se protège. On confirme au multimètre, on localise à la chaleur, on remplace, on remesure avant 12 V.",
            "A shorted input MOSFET ties 12 V to ground. The PSU protects itself. Confirm with the meter, locate with heat, replace, remeasure before 12 V.",
        ),
        "practices": [
            L("Toujours mesurer hors tension avant d'alimenter.", "Always measure unpowered before applying power."),
            L("Limite de courant basse pendant l'injection.", "Keep a low current limit during injection."),
            L("Flux + température maîtrisée, jamais 450 °C.", "Flux + controlled temperature, never 450 °C."),
        ],
    }
)

CASES.append(
    {
        "id": "case-02-vram-cap",
        "gpu_id": "rtx3070",
        "title": L("RTX 3070 — condo VRAM en court", "RTX 3070 — shorted VRAM capacitor"),
        "brief": L(
            "Ventilos à fond, écran noir. Le rail mémoire s'écroule. Un MLCC a fissuré.",
            "Fans at full speed, black screen. The memory rail collapses. An MLCC cracked.",
        ),
        "symptoms": L("Court sur le rail VRAM / 1,8 V.", "Short on the VRAM / 1.8 V rail."),
        "difficulty": 2,
        "unlock_after": ["day-02"],
        "parts": [
            part("R18", "1V8", "Rail 1,8 V", "1.8 V rail", "front", 40, 48, "rail"),
            part("CVR", "CV3", "MLCC VRAM", "VRAM MLCC", "back", 36, 52, "cap", True, "fissure visible au micro / crack under microscope", "MLCC intact"),
            part("MEM", "U2", "Puce mémoire", "Memory chip", "front", 30, 50, "vram"),
            part("GPU", "GPU", "Die GPU", "GPU die", "front", 52, 50, "gpu"),
            part("VRM", "VRM", "VRM mémoire", "Memory VRM", "front", 62, 28, "vrm"),
            part("GND", "GND", "Masse", "Ground", "front", 12, 82, "gnd"),
            part("BIOS", "BIOS", "BIOS", "BIOS", "back", 20, 36, "bios"),
        ],
        "probes": [
            probe("R18", "ohm", 0.3, 120),
            probe("CVR", "ohm", 0.2, 8000),
            probe("CVR", "diode", 0.0, 0.35),
            probe("R18", "diode", 0.004, 0.31),
            probe("R18", "voltage", 0.0, 1.8),
            probe("VCORE", "voltage", 0.0, 0.95),
            probe("MEM", "ohm", 80, 80),
        ],
        "thermal_hot": ["CVR"],
        "steps": [
            step("s1", "ohm", "R18", "Mesure le rail 1,8 V à la masse.", "Measure the 1.8 V rail to ground."),
            step("s2", "microscope", "CVR", "Au microscope, cherche un MLCC fissuré au dos.", "Under the microscope, look for a cracked MLCC on the back."),
            step("s3", "bench_psu", "R18", "Injecte 1 V limité sur le rail.", "Inject limited 1 V on the rail."),
            step("s4", "thermal", "CVR", "Le condo fissuré chauffe.", "The cracked cap heats up."),
            step("s5", "flux", "CVR", "Flux sur le MLCC.", "Flux on the MLCC."),
            step("s6", "hot_air", "CVR", "Retire le condo : ~330 °C, air doux pour ne pas souffler les voisins.", "Remove the cap: ~330 °C, gentle air so neighbours stay put.", need_flux=True, temp_min=310, temp_max=360, flow_min=25, flow_max=45),
            step("s7", "replace", "CVR", "Pose un MLCC de même valeur / tension.", "Fit an MLCC of the same value / voltage."),
            step("s8", "ohm", "R18", "Le rail ne doit plus être en court.", "The rail must no longer be shorted."),
        ],
        "tips": [
            L("1,8 V à 0,3 Ω : court, souvent un MLCC.", "1.8 V at 0.3 Ω: short, often an MLCC."),
            L("Les MLCC sont souvent au dos, sous le GPU.", "MLCCs often sit on the back, under the GPU."),
            L("Après retrait, remesure : si le court part, c'était lui.", "After removal, remeasure: if the short is gone, that was it."),
        ],
        "why": L(
            "Un MLCC fissuré se met en court et tue le rail mémoire. La carte refuse de démarrer. Localiser, retirer, remplacer, remesurer.",
            "A cracked MLCC shorts and kills the memory rail. The card will not boot. Locate, remove, replace, remeasure.",
        ),
        "practices": [
            L("Microscope avant de chauffer : ne retire pas un condo sain.", "Microscope before heating: do not pull a healthy cap."),
            L("Air doux : les 0201 s'envolent.", "Gentle air: 0201 parts fly away."),
        ],
    }
)

CASES.append(
    {
        "id": "case-03-pwm-dead",
        "gpu_id": "rx580",
        "title": L("RX 580 — VCORE absent, PWM mort", "RX 580 — missing VCORE, dead PWM"),
        "brief": L(
            "Pas de court sur le 12 V. Les ventilos tournent. Toujours pas d'image. VCORE = 0 V.",
            "No 12 V short. Fans spin. Still no image. VCORE = 0 V.",
        ),
        "symptoms": L("Séquence partielle, VCORE absent.", "Partial sequence, VCORE missing."),
        "difficulty": 2,
        "unlock_after": ["day-02"],
        "parts": [
            part("R12", "12V", "Rail 12 V", "12 V rail", "front", 84, 30, "rail"),
            part("PWM", "U5", "Contrôleur PWM", "PWM controller", "front", 58, 26, "pwm", True, "aucune activité, puce suspecte / no activity, suspect chip", "PWM OK"),
            part("VRM", "VRM", "Phases VCORE", "VCORE phases", "front", 46, 28, "vrm"),
            part("GPU", "GPU", "Die GPU", "GPU die", "front", 50, 54, "gpu"),
            part("VCORE", "VCORE", "Rail VCORE", "VCORE rail", "front", 50, 42, "rail"),
            part("BIOS", "BIOS", "BIOS", "BIOS", "back", 24, 38, "bios"),
            part("GND", "GND", "Masse", "Ground", "front", 10, 80, "gnd"),
        ],
        "probes": [
            probe("R12", "ohm", 900, 900),
            probe("VCORE", "ohm", 8, 8),
            probe("VCORE", "voltage", 0.0, 1.05),
            probe("R12", "voltage", 12.0, 12.0),
            probe("PWM", "diode", 0.12, 0.52),
            probe("PWM", "ohm", 15, 4000),
            probe("GPU", "voltage", 0.0, 1.05),
        ],
        "thermal_hot": [],
        "steps": [
            step("s1", "ohm", "R12", "Vérifie d'abord qu'il n'y a PAS de court 12 V.", "First check there is NO 12 V short."),
            step("s2", "bench_psu", "R12", "Alimente en 12 V, limite raisonnable.", "Power at 12 V with a reasonable limit."),
            step("s3", "voltage", "VCORE", "Mesure VCORE : tu dois lire 0 V.", "Measure VCORE: you should read 0 V."),
            step("s4", "diode", "PWM", "Compare la signature du contrôleur PWM.", "Compare the PWM controller signature."),
            step("s5", "flux", "PWM", "Flux sur le PWM.", "Flux on the PWM."),
            step("s6", "hot_air", "PWM", "Dépose le contrôleur ~340 °C.", "Lift the controller ~340 °C.", need_flux=True, temp_min=320, temp_max=370, flow_min=30, flow_max=50),
            step("s7", "replace", "PWM", "Pose le contrôleur neuf, bon sens.", "Fit the new controller, correct orientation."),
            step("s8", "voltage", "VCORE", "Sous tension, VCORE doit apparaître (~1 V).", "Powered, VCORE should appear (~1 V)."),
        ],
        "tips": [
            L("Pas de court ≠ carte saine. Mesure les tensions.", "No short ≠ healthy card. Measure voltages."),
            L("12 V présent + VCORE absent → VRM / enable / PWM.", "12 V present + VCORE missing → VRM / enable / PWM."),
            L("Le PWM ne chauffe pas toujours : suis les mesures.", "The PWM does not always heat: follow the measurements."),
        ],
        "why": L(
            "Sans contrôleur PWM, les MOSFET ne commutent pas. VCORE reste à 0. Ce n'est pas un court : c'est un rail manquant.",
            "Without the PWM controller the MOSFETs do not switch. VCORE stays at 0. This is not a short: it is a missing rail.",
        ),
        "practices": [
            L("Toujours vérifier enables et tensions, pas seulement les courts.", "Always check enables and voltages, not only shorts."),
            L("Respecte l'orientation du contrôleur.", "Respect controller orientation."),
        ],
    }
)

CASES.append(
    {
        "id": "case-04-die-crack",
        "gpu_id": "rtx2080ti",
        "title": L("RTX 2080 Ti — billes BGA fissurées", "RTX 2080 Ti — cracked BGA balls"),
        "brief": L(
            "Artefacts, puis plus d'image après un choc. Rails présents. Suspicion de billes sous le die.",
            "Artifacts, then no image after a shock. Rails present. Suspect balls under the die.",
        ),
        "symptoms": L("Alimentation OK, GPU instable, défaut mécanique BGA.", "Power OK, unstable GPU, mechanical BGA fault."),
        "difficulty": 3,
        "unlock_after": ["day-02"],
        "parts": [
            part("GPU", "GPU", "Die / substrat BGA", "Die / BGA substrate", "front", 50, 52, "gpu", True, "rien de visible à l'œil / nothing visible by eye", "BGA OK"),
            part("VCORE", "VCORE", "VCORE", "VCORE", "front", 50, 40, "rail"),
            part("R12", "12V", "12 V", "12 V", "front", 86, 28, "rail"),
            part("MEM", "VRAM", "Mémoires", "Memory", "front", 28, 52, "vram"),
            part("BIOS", "BIOS", "BIOS", "BIOS", "back", 22, 40, "bios"),
            part("GND", "GND", "Masse", "Ground", "back", 70, 70, "gnd"),
        ],
        "probes": [
            probe("R12", "ohm", 700, 700),
            probe("VCORE", "ohm", 6, 6),
            probe("VCORE", "voltage", 1.0, 1.0),
            probe("R12", "voltage", 12.0, 12.0),
            probe("GPU", "diode", 0.18, 0.38),
            probe("GPU", "ohm", 4, 6),
        ],
        "thermal_hot": [],
        "steps": [
            step("s1", "bench_psu", "R12", "Alimente la carte : les rails doivent être présents.", "Power the board: rails should be present."),
            step("s1b", "voltage", "VCORE", "Vérifie que VCORE est présent.", "Check that VCORE is present."),
            step("s2", "microscope", "GPU", "Inspecte le pourtour du substrat : micro-fissures possibles.", "Inspect the substrate edge: micro-cracks possible."),
            step("s3", "flux", "GPU", "Flux autour du BGA (geste d'atelier simulé).", "Flux around the BGA (simulated bench move)."),
            step("s4", "reflow", "GPU", "Reflow contrôlé ~230–250 °C équivalent profil, air modéré. Trop chaud = die mort.", "Controlled reflow, moderate air. Too hot = dead die.", need_flux=True, temp_min=220, temp_max=260, flow_min=25, flow_max=45),
            step("s5", "reball", "GPU", "Si le reflow ne suffit pas, rebillage : billes neuves, stencil.", "If reflow is not enough, reball: new balls, stencil.", need_flux=True, temp_min=220, temp_max=255, flow_min=20, flow_max=40),
            step("s6", "diode", "GPU", "Remesure la signature diode du GPU.", "Remeasure the GPU diode signature."),
        ],
        "tips": [
            L("Rails bons + artefacts après choc → penser BGA, pas MOSFET.", "Good rails + artifacts after shock → think BGA, not MOSFET."),
            L("Le reflow est un pari : parfois ça tient, parfois il faut rebiller.", "Reflow is a gamble: sometimes it holds, sometimes you must reball."),
            L("Profil thermique doux. Un die n'est pas un MOSFET.", "Gentle thermal profile. A die is not a MOSFET."),
        ],
        "why": L(
            "Les billes sous le GPU peuvent fissurer. Le contact devient intermittent. Reflow ou rebillard rétablit les jonctions, sans garantie éternelle.",
            "Balls under the GPU can crack. Contact becomes intermittent. Reflow or reball restores joints, with no eternal guarantee.",
        ),
        "practices": [
            L("Ne reflow pas une carte qui a un court non résolu.", "Do not reflow a board that still has an unresolved short."),
            L("Température plus basse que pour un petit MOSFET.", "Lower temperature than for a small MOSFET."),
        ],
    }
)

CASES.append(
    {
        "id": "case-05-bios",
        "gpu_id": "gtx1660s",
        "title": L("GTX 1660 Super — BIOS corrompu", "GTX 1660 Super — corrupted BIOS"),
        "brief": L(
            "La carte s'allume, ventilateurs OK, aucun affichage. Pas de court. Un flash raté a tué le BIOS.",
            "The card powers, fans OK, no display. No short. A failed flash killed the BIOS.",
        ),
        "symptoms": L("Hardware électrique sain, firmware mort.", "Electrically healthy, dead firmware."),
        "difficulty": 1,
        "unlock_after": ["day-02"],
        "parts": [
            part("BIOS", "U_BIOS", "EEPROM BIOS", "BIOS EEPROM", "back", 24, 42, "bios", True, "RAS visuel / nothing visual", "BIOS OK"),
            part("R12", "12V", "12 V", "12 V", "front", 85, 26, "rail"),
            part("VCORE", "VCORE", "VCORE", "VCORE", "front", 50, 40, "rail"),
            part("GPU", "GPU", "GPU", "GPU", "front", 50, 54, "gpu"),
            part("PCIE", "PCIe", "Doigt PCIe", "PCIe finger", "front", 50, 90, "connector"),
            part("GND", "GND", "Masse", "Ground", "front", 12, 80, "gnd"),
        ],
        "probes": [
            probe("R12", "ohm", 1100, 1100),
            probe("VCORE", "ohm", 7, 7),
            probe("R12", "voltage", 12.0, 12.0),
            probe("VCORE", "voltage", 0.98, 0.98),
            probe("BIOS", "diode", 0.55, 0.55),
            probe("BIOS", "ohm", 5000, 5000),
        ],
        "thermal_hot": [],
        "steps": [
            step("s1", "ohm", "R12", "Écarte le court : 12 V doit être normal.", "Rule out a short: 12 V should look normal."),
            step("s2", "bench_psu", "R12", "Alimente la carte.", "Power the board."),
            step("s3", "voltage", "VCORE", "VCORE présent : le VRM fait son travail.", "VCORE present: the VRM is doing its job."),
            step("s4", "inspect", "BIOS", "Repère la puce BIOS au dos.", "Find the BIOS chip on the back."),
            step("s5", "bios_flash", "BIOS", "Reflash avec une image propre, même modèle / même mémoire.", "Reflash with a clean image, same model / same memory."),
        ],
        "tips": [
            L("Si toutes les tensions sont bonnes, pense firmware.", "If all voltages are good, think firmware."),
            L("Un BIOS d'un autre sous-modèle peut briquer la carte.", "A BIOS from another sub-model can brick the card."),
            L("Sauvegarde l'ancien dump si tu peux encore le lire.", "Save the old dump if you can still read it."),
        ],
        "why": L(
            "Le GPU a besoin d'un BIOS valide pour s'initialiser. Tensions OK + écran noir = souvent firmware, strap, ou mémoire, pas un MOSFET.",
            "The GPU needs a valid BIOS to initialise. Voltages OK + black screen = often firmware, straps, or memory, not a MOSFET.",
        ),
        "practices": [
            L("Toujours identifier le modèle exact avant de flasher.", "Always identify the exact model before flashing."),
            L("Ne flash pas si un rail est encore en court.", "Do not flash if a rail is still shorted."),
        ],
    }
)

CASES.append(
    {
        "id": "case-06-pcie-8pin",
        "gpu_id": "rtx3080",
        "title": L("RTX 3080 — 8-pin brûlé", "RTX 3080 — burnt 8-pin"),
        "brief": L(
            "Odeur de chaud (simulée), plastique du 8-pin bruni. La carte ne démarre plus.",
            "Hot smell (simulated), browned 8-pin plastic. The card no longer starts.",
        ),
        "symptoms": L("Connecteur d'alim fondu, 12 V intermittent.", "Melted power connector, intermittent 12 V."),
        "difficulty": 2,
        "unlock_after": ["day-10"],
        "parts": [
            part("PCIE8", "8-pin", "Connecteur 8 broches", "8-pin connector", "front", 90, 16, "connector", True, "plastique bruni, pin noircie / browned plastic, blackened pin", "connecteur neuf"),
            part("R12", "12V", "Rail 12 V", "12 V rail", "front", 82, 28, "rail"),
            part("Q12", "Q12", "MOSFET entrée", "Input MOSFET", "front", 74, 30, "mosfet"),
            part("GPU", "GPU", "GPU", "GPU", "front", 48, 52, "gpu"),
            part("GND", "GND", "Masse", "Ground", "front", 10, 82, "gnd"),
            part("BIOS", "BIOS", "BIOS", "BIOS", "back", 20, 40, "bios"),
        ],
        "probes": [
            probe("PCIE8", "ohm", 1.0e7, 0.2),
            probe("R12", "ohm", 800, 800),
            probe("PCIE8", "voltage", 0.0, 12.0),
            probe("R12", "voltage", 0.0, 12.0),
            probe("VCORE", "voltage", 0.0, 0.9),
            probe("Q12", "diode", 0.46, 0.46),
        ],
        "thermal_hot": ["PCIE8"],
        "steps": [
            step("s1", "inspect", "PCIE8", "Regarde le 8-pin : traces de brûlure.", "Look at the 8-pin: burn marks."),
            step("s2", "ohm", "PCIE8", "Continuité du 12 V depuis le connecteur : souvent ouvert.", "12 V continuity from the connector: often open."),
            step("s3", "microscope", "PCIE8", "Au micro, pins reculées ou carbonisées.", "Under the scope, receded or carbonised pins."),
            step("s4", "flux", "PCIE8", "Flux sur les pattes du connecteur.", "Flux on the connector legs."),
            step("s5", "iron", "PCIE8", "Dessoude au fer, sans arracher les pads du 12 V.", "Desolder with the iron, do not rip the 12 V pads.", need_flux=True),
            step("s6", "replace", "PCIE8", "Pose un 8-pin neuf, soudures pleines.", "Fit a new 8-pin, full joints."),
            step("s7", "ohm", "PCIE8", "Continuité rétablie vers le rail 12 V.", "Continuity restored to the 12 V rail."),
        ],
        "tips": [
            L("Un 8-pin brûlé est souvent un problème de contact / câble, pas du GPU.", "A burnt 8-pin is often a contact / cable issue, not the GPU."),
            L("Vérifie aussi que le MOSFET d'entrée n'a pas souffert.", "Also check the input MOSFET did not suffer."),
            L("Soudures généreuses : le 8-pin porte beaucoup d'ampères.", "Generous joints: the 8-pin carries many amps."),
        ],
        "why": L(
            "Un mauvais contact chauffe (P = R×I²). Le plastique fond, la pin s'ouvre, le 12 V n'arrive plus. On remplace le connecteur et on vérifie l'étage d'entrée.",
            "A bad contact heats (P = R×I²). Plastic melts, the pin opens, 12 V no longer arrives. Replace the connector and check the input stage.",
        ),
        "practices": [
            L("Ne jamais forcer un 8-pin à moitié enfoncé.", "Never force a half-seated 8-pin."),
            L("Inspecter câble ET carte.", "Inspect cable AND card."),
        ],
    }
)

CASES.append(
    {
        "id": "case-07-memory",
        "gpu_id": "rx6700xt",
        "title": L("RX 6700 XT — puce mémoire morte", "RX 6700 XT — dead memory chip"),
        "brief": L(
            "Artefacts en damier, drivers qui crashent. Rails bons. Une GDDR ne répond plus.",
            "Checkerboard artifacts, driver crashes. Rails good. One GDDR chip is dead.",
        ),
        "symptoms": L("Défaut mémoire localisé, pas un court d'entrée.", "Localised memory fault, not an input short."),
        "difficulty": 3,
        "unlock_after": ["day-10"],
        "parts": [
            part("MEM0", "U1", "GDDR U1", "GDDR U1", "front", 28, 42, "vram"),
            part("MEM1", "U2", "GDDR U2", "GDDR U2", "front", 28, 58, "vram", True, "RAS à l'œil / nothing by eye", "U2 neuve"),
            part("MEM2", "U3", "GDDR U3", "GDDR U3", "front", 72, 42, "vram"),
            part("MEM3", "U4", "GDDR U4", "GDDR U4", "front", 72, 58, "vram"),
            part("GPU", "GPU", "GPU", "GPU", "front", 50, 50, "gpu"),
            part("R18", "1V8", "Rail mémoire", "Memory rail", "front", 40, 34, "rail"),
            part("VCORE", "VCORE", "VCORE", "VCORE", "front", 50, 38, "rail"),
            part("BIOS", "BIOS", "BIOS", "BIOS", "back", 22, 40, "bios"),
            part("GND", "GND", "Masse", "Ground", "front", 12, 82, "gnd"),
        ],
        "probes": [
            probe("R18", "ohm", 110, 110),
            probe("R18", "voltage", 1.8, 1.8),
            probe("VCORE", "voltage", 1.0, 1.0),
            probe("MEM1", "diode", 0.05, 0.42),
            probe("MEM0", "diode", 0.43, 0.43),
            probe("MEM1", "ohm", 2.0, 90),
            probe("R12", "ohm", 750, 750),
        ],
        "thermal_hot": ["MEM1"],
        "steps": [
            step("s1", "bench_psu", "R18", "Alimente la carte pour mesurer le rail mémoire.", "Power the board to measure the memory rail."),
            step("s1b", "voltage", "R18", "Vérifie que le rail mémoire est présent.", "Check the memory rail is present."),
            step("s2", "diode", "MEM1", "Compare les signatures diode des puces : U2 est anormale.", "Compare chip diode signatures: U2 is abnormal."),
            step("s3", "bench_psu", "R18", "Alimente, injection limitée.", "Power up, limited injection."),
            step("s4", "thermal", "MEM1", "U2 chauffe anormalement.", "U2 heats abnormally."),
            step("s5", "flux", "MEM1", "Flux sur U2.", "Flux on U2."),
            step("s6", "hot_air", "MEM1", "Dépose U2 ~350 °C, air contrôlé.", "Lift U2 ~350 °C, controlled air.", need_flux=True, temp_min=330, temp_max=375, flow_min=30, flow_max=50),
            step("s7", "replace", "MEM1", "Pose une GDDR compatible, même organisation.", "Fit a compatible GDDR, same organisation."),
            step("s8", "diode", "MEM1", "La signature doit rejoindre les autres puces.", "The signature should match the other chips."),
        ],
        "tips": [
            L("Rails OK + artefacts damier → mémoire ou BGA.", "Rails OK + checkerboard → memory or BGA."),
            L("Compare chaque puce aux voisines, mode diode.", "Compare each chip to its neighbours in diode mode."),
            L("Une puce qui chauffe seule est un bon suspect.", "A chip that heats alone is a good suspect."),
        ],
        "why": L(
            "Une GDDR morte ou en court partiel perturbe le bus. On isole par comparaison, on remplace, on revérifie tensions et signatures.",
            "A dead or partially shorted GDDR upsets the bus. Isolate by comparison, replace, recheck voltages and signatures.",
        ),
        "practices": [
            L("Note l'orientation de la puce avant de la retirer.", "Note chip orientation before removal."),
            L("Même référence / même densité, sinon straps et BIOS.", "Same part / same density, otherwise straps and BIOS."),
        ],
    }
)

GPUS = [
    {"id": "gtx1060", "name": "GeForce GTX 1060", "vendor": "NVIDIA", "year": 2016, "tdp_w": 120, "memory": "6 GB GDDR5", "notes_fr": "Pascal, 8-pin souvent, bon terrain d'entraînement.", "notes_en": "Pascal, often 8-pin, good training board.", "accent": "#76b900"},
    {"id": "gtx1080", "name": "GeForce GTX 1080", "vendor": "NVIDIA", "year": 2016, "tdp_w": 180, "memory": "8 GB GDDR5X", "notes_fr": "Étage 12 V costaud, MOSFET d'entrée classique.", "notes_en": "Beefy 12 V stage, classic input MOSFET.", "accent": "#76b900"},
    {"id": "gtx1660s", "name": "GeForce GTX 1660 Super", "vendor": "NVIDIA", "year": 2019, "tdp_w": 125, "memory": "6 GB GDDR6", "notes_fr": "Turing sans RT, BIOS souvent en cause si rails OK.", "notes_en": "Turing without RT, BIOS often the issue if rails are OK.", "accent": "#76b900"},
    {"id": "rtx2060", "name": "GeForce RTX 2060", "vendor": "NVIDIA", "year": 2019, "tdp_w": 160, "memory": "6 GB GDDR6", "notes_fr": "Première vague RT, VRM milieu de gamme.", "notes_en": "First RT wave, mid-range VRM.", "accent": "#76b900"},
    {"id": "rtx2070", "name": "GeForce RTX 2070", "vendor": "NVIDIA", "year": 2018, "tdp_w": 175, "memory": "8 GB GDDR6", "notes_fr": "Phases VRM à comparer une à une.", "notes_en": "Compare VRM phases one by one.", "accent": "#76b900"},
    {"id": "rtx2080ti", "name": "GeForce RTX 2080 Ti", "vendor": "NVIDIA", "year": 2018, "tdp_w": 250, "memory": "11 GB GDDR6", "notes_fr": "Gros BGA, sensible flexion / reflow.", "notes_en": "Large BGA, sensitive to flex / reflow.", "accent": "#76b900"},
    {"id": "rtx3070", "name": "GeForce RTX 3070", "vendor": "NVIDIA", "year": 2020, "tdp_w": 220, "memory": "8 GB GDDR6", "notes_fr": "Beaucoup de MLCC au dos, courts mémoire classiques.", "notes_en": "Many backside MLCCs, classic memory shorts.", "accent": "#76b900"},
    {"id": "rtx3080", "name": "GeForce RTX 3080", "vendor": "NVIDIA", "year": 2020, "tdp_w": 320, "memory": "10 GB GDDR6X", "notes_fr": "12-pin / 8-pin, courant énorme, connecteurs qui chauffent.", "notes_en": "12-pin / 8-pin, huge current, hot connectors.", "accent": "#76b900"},
    {"id": "rtx4070", "name": "GeForce RTX 4070", "vendor": "NVIDIA", "year": 2023, "tdp_w": 200, "memory": "12 GB GDDR6X", "notes_fr": "Ada, 12VHPWR : inspection connecteur obligatoire.", "notes_en": "Ada, 12VHPWR: connector inspection is mandatory.", "accent": "#76b900"},
    {"id": "rx580", "name": "Radeon RX 580", "vendor": "AMD", "year": 2017, "tdp_w": 185, "memory": "8 GB GDDR5", "notes_fr": "Polaris, PWM et VRM très documentés en réparation.", "notes_en": "Polaris, PWM and VRM well known in repair.", "accent": "#ed1c24"},
    {"id": "rx5700xt", "name": "Radeon RX 5700 XT", "vendor": "AMD", "year": 2019, "tdp_w": 225, "memory": "8 GB GDDR6", "notes_fr": "RDNA1, rails mémoire à surveiller.", "notes_en": "RDNA1, watch memory rails.", "accent": "#ed1c24"},
    {"id": "rx6700xt", "name": "Radeon RX 6700 XT", "vendor": "AMD", "year": 2021, "tdp_w": 230, "memory": "12 GB GDDR6", "notes_fr": "RDNA2, puces GDDR tout autour du die.", "notes_en": "RDNA2, GDDR chips around the die.", "accent": "#ed1c24"},
    {"id": "rx7800xt", "name": "Radeon RX 7800 XT", "vendor": "AMD", "year": 2023, "tdp_w": 263, "memory": "16 GB GDDR6", "notes_fr": "RDNA3, VRM dense, diagnostic patient.", "notes_en": "RDNA3, dense VRM, patient diagnosis.", "accent": "#ed1c24"},
]

ACHIEVEMENTS = [
    {"id": "first_atom", "title": L("Premier atome", "First atom"), "description": L("Terminer la leçon remedial r01.", "Finish remedial lesson r01.")},
    {"id": "bases_ok", "title": L("Bases posées", "Basics done"), "description": L("Finir le parcours physique-chimie.", "Finish the physics-chemistry track.")},
    {"id": "ohm_rookie", "title": L("Loi d'Ohm", "Ohm's law"), "description": L("Terminer le jour 1.", "Finish day 1.")},
    {"id": "first_fix", "title": L("Première carte", "First board"), "description": L("Réparer un premier cas.", "Repair a first case.")},
    {"id": "bench_regular", "title": L("Habitué de l'établi", "Bench regular"), "description": L("Réparer 5 cas.", "Repair 5 cases.")},
    {"id": "clean_hands", "title": L("Mains propres", "Clean hands"), "description": L("Finir un cas avec 900 points ou plus.", "Finish a case with 900 points or more.")},
]


def main():
    if ROOT.exists():
        for p in ROOT.rglob("*"):
            if p.is_file():
                p.unlink()
    for les in LESSONS:
        dump(ROOT / "lessons" / f"{les['id']}.json", les)
    for case in CASES:
        dump(ROOT / "cases" / f"{case['id']}.json", case)
    dump(ROOT / "gpus.json", GPUS)
    dump(ROOT / "achievements.json", ACHIEVEMENTS)
    print(f"wrote {len(LESSONS)} lessons, {len(CASES)} cases, {len(GPUS)} gpus")


if __name__ == "__main__":
    main()
