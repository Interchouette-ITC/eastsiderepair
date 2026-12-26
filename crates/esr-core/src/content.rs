use serde::{Deserialize, Serialize};

use crate::i18n::Text;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct QcmItem {
    pub prompt: Text,
    pub choices: Vec<Text>,
    pub answer: usize,
    pub explain: Text,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TdItem {
    pub prompt: Text,
    pub answer: Text,
    pub hint: Text,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Lesson {
    pub id: String,
    pub track: String,
    pub title: Text,
    pub minutes: u16,
    pub requires: Vec<String>,
    pub qcm: Vec<QcmItem>,
    pub lecture_fr: String,
    pub lecture_en: String,
    pub td: Vec<TdItem>,
    pub recap: Text,
    pub xp: u32,
    pub stub: bool,
}

fn q(fr: &str, en: &str, choices: &[(&str, &str)], answer: usize, efr: &str, een: &str) -> QcmItem {
    QcmItem {
        prompt: Text::new(fr, en),
        choices: choices.iter().map(|(f, e)| Text::new(*f, *e)).collect(),
        answer,
        explain: Text::new(efr, een),
    }
}

fn td(pfr: &str, pen: &str, afr: &str, aen: &str, hfr: &str, hen: &str) -> TdItem {
    TdItem {
        prompt: Text::new(pfr, pen),
        answer: Text::new(afr, aen),
        hint: Text::new(hfr, hen),
    }
}

pub fn lessons() -> Vec<Lesson> {
    let mut v = vec![
        Lesson {
            id: "bases-01".into(),
            track: "bases".into(),
            title: Text::new("Atomes, électrons, conducteurs", "Atoms, electrons, conductors"),
            minutes: 20,
            requires: vec![],
            qcm: vec![q(
                "Autour du noyau d'un atome, on trouve…",
                "Around the nucleus of an atom, we find…",
                &[
                    ("des électrons", "electrons"),
                    ("des vis", "screws"),
                    ("du plastique", "plastic"),
                ],
                0,
                "Les électrons tournent autour du noyau. C'est le point de départ, rien de plus.",
                "Electrons sit around the nucleus. That is the starting point, nothing more.",
            )],
            lecture_fr: r#"Tout objet est fait d'**atomes**. Un atome a un noyau et, autour, des **électrons**.

Dans le cuivre, certains électrons peuvent se déplacer d'atome en atome. Le cuivre est un **conducteur**. Le plastique retient ses électrons : c'est un **isolant**.

L'électricité, ici, c'est surtout le déplacement organisé de ces électrons dans un métal.

Tu n'as pas besoin de chimie avancée : retiens seulement que le courant, ce sont des électrons qui circulent, et qu'il leur faut un chemin en métal."#
                .into(),
            lecture_en: r#"Everything is made of **atoms**. An atom has a nucleus and, around it, **electrons**.

In copper, some electrons can hop from atom to atom. Copper is a **conductor**. Plastic holds its electrons: it is an **insulator**.

Electricity, here, is mostly those electrons moving in an organised way through metal.

You do not need advanced chemistry: remember that current is electrons flowing, and they need a metal path."#
                .into(),
            td: vec![
                td(
                    "Le cuivre laisse-t-il passer les électrons facilement ?",
                    "Does copper let electrons pass easily?",
                    "Oui, c'est un conducteur.",
                    "Yes, it is a conductor.",
                    "Pense aux fils électriques.",
                    "Think of electrical wires.",
                ),
                td(
                    "Pourquoi gaine-t-on un fil de cuivre avec du plastique ?",
                    "Why is a copper wire coated with plastic?",
                    "Le plastique est isolant : il empêche le courant de sortir du fil.",
                    "Plastic is an insulator: it stops current leaving the wire.",
                    "Isolant = les électrons ne circulent pas.",
                    "Insulator = electrons do not flow.",
                ),
            ],
            recap: Text::new(
                "Atomes, électrons, conducteur vs isolant.",
                "Atoms, electrons, conductor vs insulator.",
            ),
            xp: 40,
            stub: false,
        },
        Lesson {
            id: "bases-02".into(),
            track: "bases".into(),
            title: Text::new("Unités et notation scientifique", "Units and scientific notation"),
            minutes: 20,
            requires: vec!["bases-01".into()],
            qcm: vec![q(
                "Un électron se déplace surtout dans…",
                "An electron moves mainly in…",
                &[
                    ("un conducteur comme le cuivre", "a conductor such as copper"),
                    ("un isolant comme le plastique", "an insulator such as plastic"),
                    ("le vide d'un ventilateur", "the empty space of a fan"),
                ],
                0,
                "Les métaux laissent circuler les électrons.",
                "Metals let electrons flow.",
            )],
            lecture_fr: r#"Les grandeurs ont une **unité** : volt (V), ampère (A), ohm (Ω), watt (W).

Les préfixes utiles :
- milli (m) = 0,001
- kilo (k) = 1 000
- méga (M) = 1 000 000

Notation scientifique : 0,01 A = 1 × 10⁻² A. Sur un GPU on voit souvent 1,8 V, 12 V, 0,5 mΩ.

Savoir lire 4,7 kΩ (4700 Ω) évite de commander la mauvaise résistance."#
                .into(),
            lecture_en: r#"Quantities have a **unit**: volt (V), ampere (A), ohm (Ω), watt (W).

Useful prefixes:
- milli (m) = 0.001
- kilo (k) = 1 000
- mega (M) = 1 000 000

Scientific notation: 0.01 A = 1 × 10⁻² A. On a GPU you often see 1.8 V, 12 V, 0.5 mΩ.

Reading 4.7 kΩ (4700 Ω) stops you ordering the wrong resistor."#
                .into(),
            td: vec![
                td(
                    "Combien d'ohms dans 2,2 kΩ ?",
                    "How many ohms in 2.2 kΩ?",
                    "2200 Ω",
                    "2200 Ω",
                    "kilo = × 1000",
                    "kilo = × 1000",
                ),
                td(
                    "Écris 0,005 A en milliampères.",
                    "Write 0.005 A in milliamperes.",
                    "5 mA",
                    "5 mA",
                    "1 mA = 0,001 A",
                    "1 mA = 0.001 A",
                ),
            ],
            recap: Text::new("Unités, préfixes, puissances de dix.", "Units, prefixes, powers of ten."),
            xp: 40,
            stub: false,
        },
        Lesson {
            id: "bases-03".into(),
            track: "bases".into(),
            title: Text::new(
                "Chimie utile : oxydation, flux, plomb",
                "Useful chemistry: oxidation, flux, lead",
            ),
            minutes: 25,
            requires: vec!["bases-02".into()],
            qcm: vec![q(
                "1 kΩ vaut…",
                "1 kΩ equals…",
                &[("1000 Ω", "1000 Ω"), ("1 Ω", "1 Ω"), ("0,001 Ω", "0.001 Ω")],
                0,
                "kilo = mille.",
                "kilo = one thousand.",
            )],
            lecture_fr: r#"Une **équation chimique** décrit une transformation. Il faut autant d'atomes de chaque côté : c'est **équilibrer**.

Exemple simple : 2 H₂ + O₂ → 2 H₂O.

L'**oxydation**, ici, c'est le métal qui réagit avec l'oxygène de l'air. Le cuivre oxydé se soude mal.

Le **flux** nettoie cette couche d'oxyde pendant la soudure. Sans flux, l'étain perle et le joint est fragile.

Le **plomb** dans certaines soudures abaisse la température de fusion. Les cartes récentes sont souvent sans plomb, donc plus dures à retravailler. Dans ce jeu tu ne respires aucune fumée : en vrai, on aspire les fumées de flux."#
                .into(),
            lecture_en: r#"A **chemical equation** describes a change. Each side needs the same atom count: that is **balancing**.

Simple example: 2 H₂ + O₂ → 2 H₂O.

**Oxidation**, here, is metal reacting with oxygen in the air. Oxidised copper solders poorly.

**Flux** cleans that oxide layer while you solder. Without flux, solder beads up and the joint is weak.

**Lead** in some solders lowers melting temperature. Recent boards are often lead-free, so they are harder to rework. In this game you breathe no fumes: in real life, flux smoke is extracted."#
                .into(),
            td: vec![
                td(
                    "Pourquoi met-on du flux avant de chauffer un pad ?",
                    "Why apply flux before heating a pad?",
                    "Pour enlever l'oxyde et aider l'étain à mouiller le métal.",
                    "To remove oxide and help solder wet the metal.",
                    "Oxyde = couche qui isole un peu.",
                    "Oxide = a layer that slightly insulates.",
                ),
                td(
                    "Équilibre : H₂ + O₂ → H₂O. Combien de H₂O à droite si on met 2 H₂ et 1 O₂ ?",
                    "Balance: H₂ + O₂ → H₂O. How many H₂O on the right with 2 H₂ and 1 O₂?",
                    "2 H₂O",
                    "2 H₂O",
                    "Compte les atomes H et O.",
                    "Count H and O atoms.",
                ),
            ],
            recap: Text::new(
                "Oxydation, rôle du flux, soudure avec ou sans plomb.",
                "Oxidation, the role of flux, leaded vs lead-free solder.",
            ),
            xp: 50,
            stub: false,
        },
        Lesson {
            id: "day-01".into(),
            track: "main".into(),
            title: Text::new("Jour 1 — Qu'est-ce que l'électricité ?", "Day 1 — What is electricity?"),
            minutes: 60,
            requires: vec![],
            qcm: vec![q(
                "Le cuivre d'un fil est…",
                "The copper in a wire is…",
                &[
                    ("un conducteur", "a conductor"),
                    ("un isolant", "an insulator"),
                    ("un ventilateur", "a fan"),
                ],
                0,
                "Le cuivre laisse passer les électrons.",
                "Copper lets electrons pass.",
            )],
            lecture_fr: r#"QCM d'ouverture : on vérifie juste le vocabulaire de la mise en route.

Tout est fait d'atomes. Certains matériaux (cuivre, or) laissent circuler les **électrons** : ce sont des **conducteurs**. D'autres (plastique, caoutchouc) non : ce sont des **isolants**.

Imagine un circuit d'eau :
- Pression → **Tension** U (la poussée), volt, V
- Débit → **Courant** I (flux d'électrons), ampère, A
- Tuyau étroit → **Résistance** R, ohm, Ω

Le courant ne circule que dans une **boucle fermée**. Boucle coupée : circuit ouvert. Raccourci presque sans résistance : **court-circuit**, le problème n°1 en réparation GPU.

Loi d'Ohm : **U = R × I**
- 10 V, 5 Ω → I = 10 / 5 = 2 A
- 2 A dans 3 Ω → U = 2 × 3 = 6 V

Puissance : **P = U × I**. Un GPU en 12 V qui tire 25 A = 300 W.

Exercices du jour, réponses attendues : 3 A, 50 V, 500 Ω, 120 W, puis l'explication du court-circuit.

Sur l'établi, **Niveau 0** : mesure une résistance, règle l'alimentation, calcule le courant."#
                .into(),
            lecture_en: r#"Opening quiz: we only check the warm-up vocabulary.

Everything is made of atoms. Some materials (copper, gold) let **electrons** move: they are **conductors**. Others (plastic, rubber) do not: they are **insulators**.

Think of a water circuit:
- Pressure → **Voltage** V (the push), volt, V
- Flow → **Current** I (flow of electrons), ampere, A
- Narrow pipe → **Resistance** R, ohm, Ω

Current only flows in a **closed loop**. Broken loop: open circuit. Shortcut with almost no resistance: **short circuit**, the #1 GPU repair hunt.

Ohm's law: **V = I × R**
- 10 V, 5 Ω → I = 10 / 5 = 2 A
- 2 A through 3 Ω → V = 2 × 3 = 6 V

Power: **P = V × I**. A GPU at 12 V drawing 25 A = 300 W.

Today's exercise answers: 3 A, 50 V, 500 Ω, 120 W, then the short-circuit explanation.

On the bench, **Level 0**: measure a resistor, set the supply, compute the current."#
                .into(),
            td: vec![
                td("U = 12 V, R = 4 Ω → I = ?", "V = 12 V, R = 4 Ω → I = ?", "3 A", "3 A", "I = U / R", "I = V / R"),
                td("I = 0,5 A, R = 100 Ω → U = ?", "I = 0.5 A, R = 100 Ω → V = ?", "50 V", "50 V", "U = R × I", "V = I × R"),
                td("U = 5 V, I = 0,01 A → R = ?", "V = 5 V, I = 0.01 A → R = ?", "500 Ω", "500 Ω", "R = U / I", "R = V / I"),
                td("12 V et 10 A → combien de watts ?", "12 V and 10 A → how many watts?", "120 W", "120 W", "P = U × I", "P = V × I"),
                td(
                    "Pourquoi un court-circuit est-il dangereux ?",
                    "Why is a short circuit dangerous?",
                    "Résistance quasi nulle, donc courant énorme : chaleur, pièces brûlées, incendie.",
                    "Almost no resistance, so huge current: heat, burnt parts, fire.",
                    "I = U / R avec R presque 0.",
                    "I = V / R with R almost 0.",
                ),
            ],
            recap: Text::new(
                "U, I, R, unités, U = R×I, P = U×I, court-circuit.",
                "V, I, R, units, V = I×R, P = V×I, short circuit.",
            ),
            xp: 80,
            stub: false,
        },
        Lesson {
            id: "day-02".into(),
            track: "main".into(),
            title: Text::new(
                "Jour 2 — Résistances en série et en parallèle",
                "Day 2 — Resistors in series and parallel",
            ),
            minutes: 60,
            requires: vec!["day-01".into()],
            qcm: vec![
                q(
                    "L'unité de la tension est…",
                    "The unit of voltage is…",
                    &[("le volt", "the volt"), ("l'ampère", "the ampere"), ("l'ohm", "the ohm")],
                    0,
                    "Tension = volt (V).",
                    "Voltage = volt (V).",
                ),
                q(
                    "U = 12 V, R = 4 Ω. Le courant vaut…",
                    "V = 12 V, R = 4 Ω. Current is…",
                    &[("3 A", "3 A"), ("48 A", "48 A"), ("0,3 A", "0.3 A")],
                    0,
                    "I = U / R = 12 / 4 = 3 A.",
                    "I = V / R = 12 / 4 = 3 A.",
                ),
                q(
                    "Un court-circuit, c'est…",
                    "A short circuit is…",
                    &[
                        ("un chemin presque sans résistance", "a path with almost no resistance"),
                        ("une boucle coupée", "a broken loop"),
                        ("une pile vide", "an empty battery"),
                    ],
                    0,
                    "R ≈ 0, donc I devient énorme.",
                    "R ≈ 0, so I becomes huge.",
                ),
            ],
            lecture_fr: r#"Deux résistances **en série** : le courant est le même, les tensions s'additionnent. Rtot = R1 + R2.

Deux résistances **en parallèle** : la tension est la même, les courants s'additionnent. 1/Rtot = 1/R1 + 1/R2. Deux fois 10 Ω en parallèle = 5 Ω.

Sur une carte GPU, un condensateur ou un MOSFET **en court** se comporte comme une résistance presque nulle en parallèle sur le rail. La résistance vue depuis le 12 V s'effondre. C'est pour ça qu'on mesure d'abord **hors tension**, résistance par rapport à la masse.

Demain, dans le plan complet : le multimètre en pratique. Aujourd'hui, retiens série, parallèle, et le court comme un parallèle quasi nul."#
                .into(),
            lecture_en: r#"Two resistors **in series**: same current, voltages add. Rtot = R1 + R2.

Two resistors **in parallel**: same voltage, currents add. 1/Rtot = 1/R1 + 1/R2. Two 10 Ω resistors in parallel = 5 Ω.

On a GPU board, a **shorted** capacitor or MOSFET behaves like an almost-zero resistor in parallel on the rail. Resistance seen from 12 V collapses. That is why you first measure **power off**, resistance to ground.

Next in the full plan: the multimeter in practice. Today, remember series, parallel, and a short as a near-zero parallel path."#
                .into(),
            td: vec![
                td("10 Ω et 15 Ω en série ?", "10 Ω and 15 Ω in series?", "25 Ω", "25 Ω", "On additionne.", "Add them."),
                td("Deux 10 Ω en parallèle ?", "Two 10 Ω in parallel?", "5 Ω", "5 Ω", "Moitié pour deux égales.", "Half for two equal values."),
                td(
                    "Pourquoi un MOSFET en court fait chuter la résistance du rail 12 V ?",
                    "Why does a shorted MOSFET drop 12 V rail resistance?",
                    "Il met le 12 V presque directement à la masse, comme une résistance quasi nulle en parallèle.",
                    "It ties 12 V almost straight to ground, like a near-zero resistor in parallel.",
                    "Parallèle + R très petite.",
                    "Parallel + very small R.",
                ),
            ],
            recap: Text::new(
                "Série : on additionne. Parallèle : la résistance baisse. Court = parallèle quasi nul.",
                "Series: add. Parallel: resistance drops. Short = near-zero parallel path.",
            ),
            xp: 80,
            stub: false,
        },
    ];

    // Stubs for the rest of the 12-month plan so the path stays visible.
    let stubs = [
        ("day-03", "Jour 3 — Le multimètre", "Day 3 — The multimeter"),
        ("m2", "Mois 2 — R, C, L", "Month 2 — R, C, L"),
        (
            "m3",
            "Mois 3 — Diodes, transistors, MOSFET",
            "Month 3 — Diodes, transistors, MOSFETs",
        ),
        (
            "m4",
            "Mois 4 — Alimentations et buck",
            "Month 4 — Power supplies and buck converters",
        ),
        (
            "m5",
            "Mois 5 — Schémas et boardviews",
            "Month 5 — Schematics and boardviews",
        ),
        (
            "m6",
            "Mois 6 — Soudure, CMS, air chaud",
            "Month 6 — Soldering, SMD, hot air",
        ),
        ("m7", "Mois 7-8 — Anatomie GPU", "Months 7-8 — GPU anatomy"),
        ("m9", "Mois 9-10 — Diagnostic", "Months 9-10 — Diagnosis"),
        (
            "m11",
            "Mois 11-12 — Réparations, BGA, reball",
            "Months 11-12 — Repairs, BGA, reball",
        ),
    ];
    for (id, fr, en) in stubs {
        v.push(Lesson {
            id: id.into(),
            track: "main".into(),
            title: Text::new(fr, en),
            minutes: 60,
            requires: vec!["day-02".into()],
            qcm: vec![],
            lecture_fr: "Leçon à venir dans le plan de 12 mois. Le contenu sera ajouté comme fichier de cours.".into(),
            lecture_en: "Lesson coming later in the 12-month plan. Content will be added as a course file.".into(),
            td: vec![],
            recap: Text::new("Bientôt.", "Coming soon."),
            xp: 0,
            stub: true,
        });
    }
    v
}

pub fn lesson_by_id(id: &str) -> Option<Lesson> {
    lessons().into_iter().find(|l| l.id == id)
}
