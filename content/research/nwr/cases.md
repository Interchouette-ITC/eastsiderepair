# NorthWestRepair : catalogue de cas de réparation GPU

Source : chaîne YouTube NorthWestRepair (Tony), https://www.youtube.com/@northwestrepair. Les informations viennent des sous-titres automatiques anglais, donc certains noms de modèles ou références sont mal transcrits (ex. « 1590 » = 5090, « 570 Ti » probablement 5070 Ti). Les champs incertains ou absents de la source sont marqués « non précisé ». La difficulté (1-5) est une **estimation** pour le jeu, pas une donnée de la vidéo.

**83 cas** extraits de **81 vidéos**. Résultats : réparée : 62, partielle / résultat final non montré : 7, non réparable : 7, résultat non indiqué : 4, aucune panne trouvée : 3.

Fichiers associés : `cases.json` (données complètes), `tools-and-techniques.md` (outils et techniques), `fault-patterns.md` (pannes fréquentes par famille).

## Tableau récapitulatif

| # | Carte | Symptôme | Cause | Réparation | Diff. | Résultat | Vidéo |
|---|---|---|---|---|---|---|---|
| NWR-001 | Zotac RTX 5090 | A émis de la fumée | Un driver MOSFET en court-circuit, responsable à la fois du court-circuit 12 V et du court-circuit mémoire | Remplacement du driver MOSFET (les deux courts-circuits disparaissent) ; un MOSFET mémoire chauffant différemment remplacé par précaution ; condensateurs reposés | 3 | réparée | [FNO89k7qKVM](https://www.youtube.com/watch?v=FNO89k7qKVM) |
| NWR-002 | Asus ROG Strix RTX 3090 | Non détectée (no detect) | Régulateur PEX GS9216 mort (pas en court-circuit, simplement sans sortie) | Remplacement du GS9216 | 3 | réparée | [4N5iT1xBfnk](https://www.youtube.com/watch?v=4N5iT1xBfnk) |
| NWR-003 | Asus TUF RTX 4070 Ti | Pas d'affichage, ne consomme pas de courant | Dégât liquide : deux résistances 0 ohm faisant office de fusibles grillées | Remplacement des deux résistances 0 ohm | 2 | réparée | [BOA53YdTRM0](https://www.youtube.com/watch?v=BOA53YdTRM0) |
| NWR-004 | EVGA GTX 980 Ti Kingpin | Le PC ne s'allume pas avec la carte ; 12 V en court-circuit au slot | Driver MOSFET claqué (trou) ; contrôleur PWM avec soudures défaillantes | Remplacement du driver MOSFET ; reflow des broches du contrôleur -> signaux bons | 3 | réparée | [Ikv48DAdIoo](https://www.youtube.com/watch?v=Ikv48DAdIoo) |
| NWR-005 | RTX 4090 (Asus, 'capacitor plague') | Ne s'allume pas, 0,25 A | Condensateurs en court-circuit/fissurés (problème de condensateurs Asus) et fusible PEX au dos grillé | Retrait/remplacement des condensateurs défectueux (trois) ; remplacement du fusible PEX par un fusible 4 A | 3 | réparée | [0cA1hO7WV3E](https://www.youtube.com/watch?v=0cA1hO7WV3E) |
| NWR-006 | Nvidia RTX PRO 4000 Blackwell | Poste parfois, erreur 43, plantages/gels en test | Microfissure suspectée sous le cœur (non confirmée visuellement dans la transcription) | Cœur retiré et rebillé | 4 | partielle / résultat final non montré | [JMNjc7WkNBg](https://www.youtube.com/watch?v=JMNjc7WkNBg) |
| NWR-007 | Asus Prime RTX 5070 Ti (transcrit « 570 Ti », incertain) | Fuite d'eau ; pas d'alimentation, faible courant | Dégât d'eau/corrosion : puce de séquence UP0132Q en court-circuit, résistance d'enable corrodée | Remplacement de la UP0132Q ; reflow de la broche corrodée du driver MOSFET ; 1,2 V et PEX reviennent | 3 | réparée | [K46yfO3hbRs](https://www.youtube.com/watch?v=K46yfO3hbRs) |
| NWR-008 | RTX A6000 (HP) + RTX 6000 Ada | A6000 non détectée ; RTX 6000 Ada qui scintille | Aucune panne trouvée sur les cartes ; câble d'alimentation mal branché / risers suspects | Aucune réparation ; conseil d'essayer un autre PC/riser | 1 | aucune panne trouvée | [6SsCilVBFc8](https://www.youtube.com/watch?v=6SsCilVBFc8) |
| NWR-009 | Gigabyte RTX 4080 | Condensateur arraché selon le client ; pas d'alimentation, juste un petit pic | Dommage physique : bobine 5 V et condensateurs arrachés | Remplacement de la bobine et des condensateurs ; 1,8 V/mémoire/cœur présents | 2 | réparée | [MOp596LwYOI](https://www.youtube.com/watch?v=MOp596LwYOI) |
| NWR-010 | Asus Strix (modèle non précisé dans la transcription) | Erreurs au test mémoire sur TOUS les canaux | Résistance de strap arrachée (configuration mémoire) et résistance power-good 5 V abîmée | Remplacement des deux résistances (aide à l'air chaud) | 3 | résultat non indiqué | [Wcx5F9WKeAE](https://www.youtube.com/watch?v=Wcx5F9WKeAE) |
| NWR-011 | RTX 3080 Ti | Venue pour changer un ventilateur ; sous charge le PCIe Gen3 tombe en Gen1, puis non détectée sur une carte mère (Maximus) mais détectée sur des cartes plus anciennes | Condensateur défectueux sur la 16e ligne de données PCIe | Remplacement du condensateur -> fonctionne en x16 Gen3 | 3 | réparée | [fJwvEIgEkFQ](https://www.youtube.com/watch?v=fJwvEIgEkFQ) |
| NWR-012 | Nvidia CMP 170HX (minage/datacenter, HBM) | Non détectée | U-gate d'activation du cœur arraché | Remplacement du U-gate (référence différente, même fonction) ; tous les étages fonctionnent | 2 | réparée | [eAIKS9Sle0s](https://www.youtube.com/watch?v=eAIKS9Sle0s) |
| NWR-013 | MSI RTX 3080 | Erreur 43 / erreurs mémoire sur B0 (puce du milieu) | Résistance défectueuse associée à la puce mémoire B0 | Remplacement de la résistance | 2 | réparée | [p5-XHB6m-PY](https://www.youtube.com/watch?v=p5-XHB6m-PY) |
| NWR-014 | Inno3D iChill RTX 4090 (waterblock d'usine) | Morte | Buck converter 1,8 V AOZ2261N au dos corrodé/défaillant | Remplacement du AOZ2261N avec préchauffage d'une grande zone ; résidu silicone empêchant l'étamage nettoyé | 3 | réparée | [sSk1jMhqd7w](https://www.youtube.com/watch?v=sSk1jMhqd7w) |
| NWR-015 | RTX 5090 (Gigabyte, mastic thermique) | Écran noir, deux ateliers ont échoué | Mastic thermique en excès ; après nettoyage, switch BIOS encrassé empêchant le post | Nettoyage du mastic (kérosène, ultrasons) ; nettoyage/actionnement du switch BIOS -> poste sur les deux positions | 2 | réparée | [vkSna4cbLwg](https://www.youtube.com/watch?v=vkSna4cbLwg) |
| NWR-016 | EVGA RTX 3090 Kingpin | Ne poste pas, ne consomme presque rien | Fusible grillé puis condensateur claqué en court-circuit ; condensateurs de lignes de données arrachés | Fusible remplacé (par un 10 A) ; condensateurs rouillés/oxydés remplacés depuis un donneur EVGA ; condensateurs de lignes de données remplacés | 3 | partielle / résultat final non montré | [LVakanQD9gc](https://www.youtube.com/watch?v=LVakanQD9gc) |
| NWR-017 | EVGA RTX 3090 | Mod en cuivre ; fumée blanche selon le client | Puce grillée et microcontrôleur LED/ventilateurs grillé | Remplacement des deux puces ; piste réparée par fil ; flash MCU échoue avec puces neuves suspectées fausses -> contrôleur d'un donneur EVGA 3060 Ti ; reset des défauts Precision X | 4 | réparée | [bBLaPBWTyfc](https://www.youtube.com/watch?v=bBLaPBWTyfc) |
| NWR-018 | Zephyr RTX 4070 (rose) | Ventilateurs à 100 %, bip d'erreur mémoire | Puce mémoire C1 défectueuse (puces Micron GDDR6X D8BZC de 2 Go notées comme mourant sur les 40) | Remplacement de la puce mémoire C1 | 3 | réparée | [dr3ynNJgHTo](https://www.youtube.com/watch?v=dr3ynNJgHTo) |
| NWR-019 | Sapphire RX 7900 XTX Gaming OC | Tombée, morte | Chute : condensateur en court-circuit et composants arrachés au dos | Retrait du condensateur en court-circuit ; petits condensateurs remplacés depuis un donneur ; tensions 0,75, VPP, 1,8, SoC, mémoire, VDDC présentes | 3 | réparée | [6UzehYqv7n0](https://www.youtube.com/watch?v=6UzehYqv7n0) |
| NWR-020 | Nvidia RTX A6000 | Atelier précédent n'arrivait pas à lire le VBIOS ; non détectée, la carte mère se plaint du BIOS | Résistances arrachées près de la puce BIOS | Remplacement des résistances | 2 | réparée | [6zL6HVc_2JA](https://www.youtube.com/watch?v=6zL6HVc_2JA) |
| NWR-021 | MSI RTX 2080 Ti Lightning | Artefacts | Puce mémoire morte et résistance pull-down défectueuse ; switch BIOS oxydé | Reball, remplacement de la puce Samsung 1 Go, remplacement de la résistance par 120 ohms ; test mémoire réussi | 4 | réparée | [9VmZVgqWtzQ](https://www.youtube.com/watch?v=9VmZVgqWtzQ) |
| NWR-022 | Nvidia RTX PRO 6000 Blackwell | Tuée par un waterblock ; bobine arrachée selon le client | Pression du waterblock : bobine et condensateurs arrachés | Bobine remplacée (préchauffage par le dessous), condensateurs remplacés depuis un donneur | 3 | réparée | [2Q2-MpMRYuA](https://www.youtube.com/watch?v=2Q2-MpMRYuA) |
| NWR-023 | Nvidia A40 (Tesla, 48 Go) | Le système ne démarre pas avec la carte branchée ; pas d'alimentation | Driver MOSFET défectueux provoquant l'arrêt du contrôleur | Remplacement du driver MOSFET ; signal propre à l'oscilloscope ; détectée | 4 | réparée | [8gYMsbAeQq8](https://www.youtube.com/watch?v=8gYMsbAeQq8) |
| NWR-024 | MSI RTX 5090 Vanguard | Ne fonctionne pas, pas d'alimentation (~0,5 A) | Puce de séquence 3,3 V défectueuse (et connecteur abîmé) | Connecteur remplacé ; puce de séquence 3,3 V remplacée depuis un donneur Gigabyte (soudure au plomb) ; power good, mémoire, 1,2/cœur reviennent | 4 | réparée | [IqRT_ApVlx4](https://www.youtube.com/watch?v=IqRT_ApVlx4) |
| NWR-025 | RTX 5070 Ti | PCB fissuré, la carte ne s'allume pas | Pistes internes coupées par la fissure du PCB | Reconstruction des pistes par fils de pontage (35 AWG alimentation, 40 AWG signal), masque UV pour isoler les plans internes ; image ; test à froid au réfrigérateur OK | 5 | réparée | [eefe7j0TWqk](https://www.youtube.com/watch?v=eefe7j0TWqk) |
| NWR-026 | Asus RTX 5090 | À moitié réparée par un autre atelier : carte d'origine fissurée, cœur transplanté sur une carte donneuse, puces mémoire retirées et envoyées en vrac | Pads arrachés sous la mémoire et puces mémoire retirées | Réparation des pads ; puces mémoire nettoyées/rebillées et ressoudées ; poste ; panne ultérieure -> reflow + ultrasons ; problème de switch BIOS -> actionné, poste | 5 | réparée | [gas6Vbbhcpg](https://www.youtube.com/watch?v=gas6Vbbhcpg) |
| NWR-027 | Asus ROG Strix RTX 2080 | Pas d'alimentation, ~0,25 A ; déjà massacrée (flux partout) | Plusieurs défauts : diode en court-circuit, puce de séquence 3,3 V en court-circuit, driver MOSFET mort, puis puces de monitoring d'alimentation mortes | Diode, UP132Q (donneur 2080 Ti Strix) et driver MOSFET remplacés ; poste, test mémoire réussi ; ensuite les deux puces de monitoring au dos remplacées -> fréquence normale | 5 | réparée | [kXWbkr2lqCQ](https://www.youtube.com/watch?v=kXWbkr2lqCQ) |
| NWR-028 | Nvidia Tesla V100 32 Go (HBM2) | Connecteur d'alimentation manquant/retiré après manipulation précédente | Connecteur d'alimentation absent et piste sense cassée | Fils soudés directement dans les trous ; piste sense réparée par fil ; résine UV pour fixer et isoler ; réglages BIOS 4G decoding / CSM | 3 | réparée | [lyZFIBEY_1k](https://www.youtube.com/watch?v=lyZFIBEY_1k) |
| NWR-029 | RTX 5090 Astral (titre) ; la transcription dit Asrock | Tuée par overclocking extrême selon le client ; shunt mods, fils, époxy | Pad arraché dans un coin sous le cœur | Reball du cœur ; poste après avoir rebranché les câbles (oxydation après cycle thermique) ; Heaven OK ; diode de protection surchauffe manquante sous l'époxy remplacée depuis un donneur | 4 | réparée | [m8LOHRg81F0](https://www.youtube.com/watch?v=m8LOHRg81F0) |
| NWR-030 | EVGA RTX 3090 | Retour sous garantie ; perd l'alimentation par intermittence ; le 1,8 V se perdait | Bobine défaillante puis buck converter 5 V défectueux | Bobine remplacée ; buck converter remplacé par un neuf (chaleur douce) ; sortie 5 V | 3 | partielle / résultat final non montré | [oR_U9jW2c54](https://www.youtube.com/watch?v=oR_U9jW2c54) |
| NWR-031 | RTX 4080 Super OEM (Dell/HP) | Ne s'allume pas (pic puis rien) | Pistes internes brûlées (défaut d'usine selon lui) et piste de surface cassée | Réparation des pistes internes au fil 0,02 mm + masque ; pontage ; réparation de la piste/pad de surface ; PEX revient | 5 | réparée | [oZlkXi1oAD8](https://www.youtube.com/watch?v=oZlkXi1oAD8) |
| NWR-032 | Nvidia RTX A2000 | Non détectée | Diode manquante près du contrôleur multiphase | Diode remplacée depuis un donneur ; cœur, mémoire, PEX présents | 2 | réparée | [v5r8ZbcRgK8](https://www.youtube.com/watch?v=v5r8ZbcRgK8) |
| NWR-033 | MSI RTX 4090 | Tuée par une boisson énergisante (liquide renversé) | Liquide : corrosion et courts-circuits multiples (MOSFET, condensateur, via, bobine) | Remplacement des MOSFET, condensateur, composants abîmés ; cratère rebouché ; doigts PCIe restaurés et redorés ; via réparé ; bobine et autre driver MOSFET remplacés | 5 | réparée | [QoWOYNPwqwE](https://www.youtube.com/watch?v=QoWOYNPwqwE) |
| NWR-034 | Gigabyte RTX 5090 | Dommage physique (chute ?) ; refroidisseur cassé, backplate tordue, RMA refusée | Puce mémoire en court-circuit | Mastic nettoyé au kérosène ; puce mémoire qui brillait remplacée ; une autre puce cassée en deux ; poste | 3 | réparée | [-2x0fYSSmbc](https://www.youtube.com/watch?v=-2x0fYSSmbc) |
| NWR-035 | Gigabyte RTX 5090 | Aucun signe de vie (atelier précédent) | Fusible fissuré à l'intérieur (flexion/choc) ; puis puce mémoire A1 | Fusible remplacé ; erreur mémoire A1 -> puce A1 rebillée | 3 | réparée | [cHOFRilFcSM](https://www.youtube.com/watch?v=cHOFRilFcSM) |
| NWR-036 | MSI RTX 4090 Gaming Trio | Plante dans certaines conditions (~45 % TDP) ; sur le banc ne poste pas | Problème mémoire A1 (puce de coin) | Reball (cœur, déduit de A1 en coin) | 4 | résultat non indiqué | [Sv6uuTFfm6I](https://www.youtube.com/watch?v=Sv6uuTFfm6I) |
| NWR-037 | Gigabyte RTX 4060 (sans backplate) | Signalée sans image / ne poste pas | Aucune panne électrique ; pads manquants et corrosion sous une puce mémoire | Pads remplacés ; puce mémoire rebillée par précaution | 2 | aucune panne trouvée | [L6w8SIss8H0](https://www.youtube.com/watch?v=L6w8SIss8H0) |
| NWR-038 | AMD RX 7900 XTX | Non détectée | U-gate au dos arraché par le dissipateur NVMe de la carte mère | U-gate remplacé, pad arraché ponté par un fil ; condensateur entaillé reflué ; rampe de résine UV devant le transistor pour dévier le dissipateur | 3 | réparée | [a_0s5TYqsgk](https://www.youtube.com/watch?v=a_0s5TYqsgk) |
| NWR-039 | ASRock RX 7900 XTX | Défaut d'usine caché (symptôme non clairement indiqué) | Composant non soudé d'usine sous le driver MOSFET | Driver MOSFET remplacé ; driver MOSFET fonctionne à l'oscilloscope ; image, charge légère sans artefacts | 3 | réparée | [xtOweXVaHQc](https://www.youtube.com/watch?v=xtOweXVaHQc) |
| NWR-040 | XFX RX 7900 XTX | Seulement 0,8 A | Cœur mort | Aucune (irréparable) | 5 | non réparable | [1alAiTouG_Y](https://www.youtube.com/watch?v=1alAiTouG_Y) |
| NWR-041 | ASRock RX 7900 XTX | Pas d'alimentation/rien à l'écran ; détectée, pas d'image | Puce mémoire F0 défaillante (zone de flexion) | Reball avec soudure au plomb, reflow des puces voisines | 4 | réparée | [1alAiTouG_Y](https://www.youtube.com/watch?v=1alAiTouG_Y) |
| NWR-042 | Asus ROG Strix RTX 3090 | « Screw of death » : vis trop longue enfoncée dans les couches du PCB après changement de pads | Vis trop longue ayant percé le PCB : 3 driver MOSFET et le contrôleur de phases détruits | Remplacement des driver MOSFET et du contrôleur de phases ; cœur survécu | 4 | réparée | [lzKnpMOzWAY](https://www.youtube.com/watch?v=lzKnpMOzWAY) |
| NWR-043 | Gigabyte (modèle non précisé ; RMA refusée pour dommage de coin) | Poste mais sous FurMark ventilateurs à fond, extinction à pleine charge | Carte voilée et pâte sèche ; surchauffe du hotspot | Carte remise à plat, pâte remplacée ; plus de plantage | 2 | réparée | [eXlVnZHgVgU](https://www.youtube.com/watch?v=eXlVnZHgVgU) |
| NWR-044 | MSI RTX 5090 SUPRIM | Ventilateurs tournent mais seulement ~1 A | Résistance à moitié cassée au dos près du DisplayPort | Résistance remplacée ; cœur, MSVDD, mémoire, PEX reviennent | 2 | réparée | [uAxUqMkU9fk](https://www.youtube.com/watch?v=uAxUqMkU9fk) |
| NWR-045 | RTX 4090 (passée par un autre atelier) | Plante à l'initialisation des pilotes ; cœur à 100 °C même pendant le test mémoire | Pads mal remontés par un autre atelier | Pads (2 mm mémoire) et pâte (GD2) remplacés | 2 | résultat non indiqué | [F0rjLXrDq68](https://www.youtube.com/watch?v=F0rjLXrDq68) |
| NWR-046 | MSI RTX 4080 | Alimentation du PC a explosé, la carte ne marchait plus | Aucune panne trouvée | Aucune | 1 | aucune panne trouvée | [F0rjLXrDq68](https://www.youtube.com/watch?v=F0rjLXrDq68) |
| NWR-047 | RTX 4090 Founders Edition (première révision) | Ne poste pas, non détectée | Petite puce près du buck converter mémoire défectueuse | Puce remplacée depuis un donneur Gigabyte ; signal oscillateur bon | 4 | réparée | [KvsvqIGQaVA](https://www.youtube.com/watch?v=KvsvqIGQaVA) |
| NWR-048 | EVGA RTX 3090 | Voyant rouge | Driver MOSFET mort + fusible grillé ; PMIC dégradé | Driver MOSFET et fusible remplacés ; PMIC remplacé par précaution -> ne chauffe plus, résistance 12 V normalisée | 3 | réparée | [tklaBHjFcyw](https://www.youtube.com/watch?v=tklaBHjFcyw) |
| NWR-049 | RTX 4090 | Superposition ne se lance pas, test mémoire plante après ~3 itérations, FurMark gèle après quelques secondes, Windows ~5 FPS ; pas de surchauffe | Cœur mort (zone spécifique sollicitée par Steel Nomad) | Aucune : cuisson sans effet | 5 | non réparable | [PapmaDM8AII](https://www.youtube.com/watch?v=PapmaDM8AII) |
| NWR-050 | Zotac RTX 3080 Ti | Quelque chose a brûlé/fumé | Connecteurs d'alimentation fondus (mauvais branchement probable) | Remplacement des deux connecteurs (crochets plastiques cassés en les serrant ; respecter l'orientation/encoche, donneur Zotac) ; pads 2 mm remplacés | 2 | réparée | [t0Nq_AwsiDc](https://www.youtube.com/watch?v=t0Nq_AwsiDc) |
| NWR-051 | EVGA RTX 3090 | Tous les rails 12 V en court-circuit sauf celui du slot PCIe ; tous les fusibles grillés | Plusieurs condensateurs 12 V en court-circuit ; PMIC défectueux | Condensateurs en court retirés ; tous les condensateurs électrolytiques 12 V remplacés (16 V, 270 µF) ; fusibles remplacés ; PMIC remplacé ; TDP normal | 4 | réparée | [EzqlYgpisPk](https://www.youtube.com/watch?v=EzqlYgpisPk) |
| NWR-052 | Sapphire RX 7900 XTX | Non détectée ; cassée une deuxième fois de la même façon après une réparation précédente | U-gate au dos arraché | U-gate remplacé ; pads arrachés pontés par fils (brûler le vernis du fil) ; résine UV transparente pour que l'objet glisse dessus | 3 | réparée | [aKn7wkcGPhM](https://www.youtube.com/watch?v=aKn7wkcGPhM) |
| NWR-053 | RTX 5090 Founders Edition | Pas d'alimentation, presque aucun courant ; métal liquide sur le cœur ; connecteur abîmé déjà remplacé sans effet | Buck converter défectueux (sortie présente mais pas de power good) | Buck converter remplacé ; 1,2, séquence 3,3, mémoire, cœur reviennent | 4 | réparée | [GJCYav0RzOA](https://www.youtube.com/watch?v=GJCYav0RzOA) |
| NWR-054 | Nvidia RTX PRO 6000 Blackwell (format FE) | Dommage physique au connecteur ; pas d'affichage | Bobine arrachée et probablement dommage sous le cœur ; nappe/adaptateur d'affichage abîmé | Reball du cœur ; bobine remplacée depuis un donneur ; adaptateur d'affichage/refroidisseur du donneur monté ; test mémoire sans erreur | 5 | réparée | [erwFSfK6Ibk](https://www.youtube.com/watch?v=erwFSfK6Ibk) |
| NWR-055 | Nvidia RTX PRO 6000 Blackwell | Tuée par un waterblock ; pas d'alimentation | Adaptateur d'alimentation, puis problème sous le cœur/mémoire (waterblock) ; puce mémoire en court-circuit sur le 1,8 V | Adaptateur aftermarket ; reball cœur et mémoire ; reflow du cœur avec flux -> poste, GPU-Z x16, 98 Go ; ensuite surchauffe ~15-20 °C de plus -> chambre à vapeur suspectée ; câble d'affichage sale/oxydé causant absence d'image | 5 | réparée | [PIt_02rTgx0](https://www.youtube.com/watch?v=PIt_02rTgx0) |
| NWR-056 | EVGA RTX 2080 Super | Morte après nettoyage à l'air comprimé | Fusible grillé puis puce de limitation de puissance défectueuse ; réglage ventilateurs | Fusible remplacé ; puce de limitation remplacée ; reset des défauts Precision X -> -15 °C | 3 | réparée | [uLMzGwvoOuc](https://www.youtube.com/watch?v=uLMzGwvoOuc) |
| NWR-057 | PNY RTX 4080 | « Presse-papier » selon le client ; ne poste pas | Problème sous le cœur (soupçonné) | Reball du cœur et de cette puce mémoire ; quelques condensateurs morts à cause de la chaleur remplacés ; poste | 4 | réparée | [iY1X1_GXxaE](https://www.youtube.com/watch?v=iY1X1_GXxaE) |
| NWR-058 | Asus TUF RTX 5090 | Courant instable 3-4 A ; déjà modifiée/ouverte | Condensateurs arrachés avec pads de masse | Condensateurs 270 µF 16 V remplacés depuis un donneur Asus ; pads de masse arrachés : gratté jusqu'à la couche de masse interne et soudé directement | 3 | partielle / résultat final non montré | [vkb0buscnxc](https://www.youtube.com/watch?v=vkb0buscnxc) |
| NWR-059 | Gigabyte RTX 5090 | A lâché d'un coup, morte ; avait un waterblock, sans pads, cœur sec | Cœur détaché (reball nécessaire) et BIOS corrompu/vide ; switch BIOS suspecté | Reball du cœur ; BIOS reflashé ; poste | 4 | réparée | [iKhBmLbaoJQ](https://www.youtube.com/watch?v=iKhBmLbaoJQ) |
| NWR-060 | MSI RTX 5090 (restauration) | Carte reçue comme donneuse de Chine, cœur/mémoire retirés sans soin, condensateurs électrolytiques gonflés/surchauffés | Résistance manquante près de la puce A1 (arrachée lors du démontage du donneur) | Résistance remplacée depuis un donneur ; poste | 4 | réparée | [rjt0DYx9al4](https://www.youtube.com/watch?v=rjt0DYx9al4) |
| NWR-061 | Gigabyte RTX 4090 Windforce V2 | Dégât d'expédition ; RMA refusée (pad PCB perdu) | Dommage physique d'expédition + pads arrachés sous mémoire/cœur | U-gate et composants remplacés ; pads restaurés avec pads et queues de pads ; masque UV ; condensateurs 1 pF de lignes de données depuis un donneur Asus ; reball cœur puis puce mémoire A1 ; poste | 5 | réparée | [k77kSkw9H2Q](https://www.youtube.com/watch?v=k77kSkw9H2Q) |
| NWR-062 | EVGA RTX 3090 | Voyant rouge ; passée au moins 3 fois en RMA (autocollants empilés) | Driver MOSFET défectueux et fusible grillé | Fusible et deux driver MOSFET remplacés ; courts disparus ; phases régulières à l'oscilloscope ; poste ; Heaven fréquence max, relevés de puissance à peu près corrects | 3 | partielle / résultat final non montré | [ecMrQzIn3b8](https://www.youtube.com/watch?v=ecMrQzIn3b8) |
| NWR-063 | RTX 4090 | Dommage physique : doigts PCIe abîmés/délaminés, PCB fissuré | Dommages physiques : doigts, fusible fissuré, puce mémoire A1, pistes coupées par la fissure dont la mesure du shunt | Doigts réparés ; fusible remplacé ; puce A1 rebillée, pads réparés ; pistes réparées ; fil de pontage sur la mesure du shunt | 5 | réparée | [FqImiDAprJk](https://www.youtube.com/watch?v=FqImiDAprJk) |
| NWR-064 | PowerColor RX 7900 XTX | Plante ; ne poste pas | Cœur mort (chiplets) | Aucune (abandon) | 5 | non réparable | [HSTWmQMkZEw](https://www.youtube.com/watch?v=HSTWmQMkZEw) |
| NWR-065 | ASRock RX 7900 XTX Phantom Gaming | Pas d'affichage ; déjà manipulée/refluée | Cœur mort (chiplets suspectés séparés) ; puces mémoire abîmées | Aucune (cœur mort confirmé par transplantation) | 5 | non réparable | [mOgiWhhzQbA](https://www.youtube.com/watch?v=mOgiWhhzQbA) |
| NWR-066 | EVGA (3090 probable, « cursed EVGA ») | Voyant rouge, retour sous garantie | Driver MOSFET et fusible ; puce de monitoring avant défectueuse | Driver MOSFET et fusible remplacés ; puce de monitoring avant remplacée par celle du dos ; mise sous tension contrôlée avec caméra thermique ; rails 12 V identiques en mode diode ; relevés équilibrés ~12 W/9 W/12 W | 4 | réparée | [MGFoto5VBk0](https://www.youtube.com/watch?v=MGFoto5VBk0) |
| NWR-067 | EVGA RTX 3090 | Non détectée, voyant rouge sur le connecteur d'alimentation, pas d'alimentation ; déjà réparée (condensateurs électrolytiques 12 V en court-circuit) | Contrôleur tirant DRVON à la masse, puis MOSFET Q9/Q7 partiellement défaillants | Contrôleur, U-gate, Q9 et Q7 remplacés ; après Q7 démarrage instantané et constant | 5 | réparée | [ubwtPi07wak](https://www.youtube.com/watch?v=ubwtPi07wak) |
| NWR-068 | Nvidia H200 NVL | Ne s'allume pas ; broches sense S3/S4 du connecteur 12 V haute puissance court-circuitées ensemble et pliées | Broches sense du connecteur abîmées ; problème de détection du câble | Broches reconstruites ; une résistance retirée pour déconnecter la broche du power good et tromper la carte -> s'allume ; ses systèmes donnent erreur 12, renvoyée au client pour vérification | 4 | résultat non indiqué | [YQbbBSp5jis](https://www.youtube.com/watch?v=YQbbBSp5jis) |
| NWR-069 | AMD Radeon Pro W7800 | Perte d'affichage intermittente (note d'abord lue comme pas d'affichage) | Microfissure/pads sous les puces mémoire du bas (Samsung) | Reball des deux puces mémoire du bas ; poste même en pliant la carte | 4 | partielle / résultat final non montré | [xRsEug7vwcY](https://www.youtube.com/watch?v=xRsEug7vwcY) |
| NWR-070 | RTX 5090 Founders Edition | Détruite par un waterblock EK : vis enfoncée dans la carte près de la zone des connecteurs d'affichage | Vis du waterblock ayant percé le PCB et coupé des pistes | Fils de pontage pour les pistes coupées ; alimentation revient ; poste ; un DisplayPort perdu / image basse résolution | 4 | réparée | [QqEw7wYhEqU](https://www.youtube.com/watch?v=QqEw7wYhEqU) |
| NWR-071 | MSI RTX 4080 | Plante ; pas d'affichage sur aucun port ; détectée ; test mémoire passe ; fonctionne en secondaire ; tourne en x8 | Pads arrachés sous le cœur (affaissement/flexion) | Pads réparés, cœur rebillé ; poste | 4 | réparée | [YRG0CkS4p0k](https://www.youtube.com/watch?v=YRG0CkS4p0k) |
| NWR-072 | Asus ROG Astral RTX 5090 | A cessé de fonctionner après waterblock ; métal liquide partout sur la carte, sous les puces mémoire, autour du cœur | Métal liquide (soupçonné) ; cause exacte non établie | Aucune : même erreur MODS après reball | 5 | non réparable | [rM1hAbNIvw4](https://www.youtube.com/watch?v=rM1hAbNIvw4) |
| NWR-073 | EVGA RTX 3080 | L'alimentation du PC se coupe = court-circuit ; note client mentionnant une résistance de mesure | Deux condensateurs 12 V en court-circuit, fusible grillé ; PMIC avant défectueux | Condensateurs et fusible remplacés ; shunt ressoudé ; PMIC avant remplacé par la puce du dos ; tensions OK, TDP ~98 % ; fusible et shunt remplacés depuis un donneur 4090, TDP 100 % sous plus de charge | 4 | réparée | [o_6HaUzr0uI](https://www.youtube.com/watch?v=o_6HaUzr0uI) |
| NWR-074 | Nvidia Quadro RTX 8000 (48 Go) | Pas d'alimentation | Puce en court-circuit puis régulateur 3,3 V auxiliaire en court-circuit | Les deux puces remplacées depuis des donneurs ; poste ; test mémoire réussi ; ensuite chambre à vapeur trouée, surchauffe -> refroidisseur HS, carte électriquement réparée | 4 | réparée | [DB1KkQsZe5Q](https://www.youtube.com/watch?v=DB1KkQsZe5Q) |
| NWR-075 | MSI RTX 3090 Ventus | A fumé dans un autre atelier de réparation | Driver MOSFET grillé et bobine fissurée | Driver MOSFET et bobine remplacés ; court disparu ; signal du driver MOSFET vérifié à l'oscilloscope ; image | 3 | réparée | [QV_12agqNOg](https://www.youtube.com/watch?v=QV_12agqNOg) |
| NWR-076 | EVGA RTX 3090 (révision inhabituelle) | S'allumait puis mettait le 12 V en court-circuit, ressemblait à un driver MOSFET | Puce contrôleur ventilateur/LED en court-circuit ; puis contrôle PWM des ventilateurs défaillant | Puce retirée (ventilateur/LED perdus) ; partie 1, issue ouverte | 4 | partielle / résultat final non montré | [XWk_36VLGic](https://www.youtube.com/watch?v=XWk_36VLGic) |
| NWR-077 | PowerColor RX 6800 | Ne poste pas, non détectée, ventilateurs à 100 % | Cœur mort | Aucune | 5 | non réparable | [TiSXPBqqTKg](https://www.youtube.com/watch?v=TiSXPBqqTKg) |
| NWR-078 | Gigabyte RTX 4080 | RMA refusée (flèche autocollante) ; liquide entré par un trou de la backplate | Corrosion due au liquide : résistances autour de la puce de monitoring | Résistances remplacées ; puce de monitoring ressoudée ; 1,8, 1,2, PEX, mémoire, cœur présents ; ne postait pas -> port HDMI nettoyé au nettoyant contact -> poste | 3 | réparée | [7mr_7WNEURk](https://www.youtube.com/watch?v=7mr_7WNEURk) |
| NWR-079 | MSI RTX 3070 Ti | Aspect neuf, sceau d'usine ; panne non précisée | Problème mémoire/sous le cœur (puce mémoire désignée par le test) | Reball du cœur (et de la puce, implicite) ; résistances et alimentation normales ; test mémoire réussi ; poste | 4 | réparée | [-faox7tpqy8](https://www.youtube.com/watch?v=-faox7tpqy8) |
| NWR-080 | Asus ROG Strix RTX 4090 | Affiche 0 V, 0 W et 0 % TDP mais fonctionne normalement ; sceau intact mais déjà ouverte (pâte sur les pads) | Pistes abîmées par une vis | Pistes restaurées ; pas de court 12 V ni 3,3 V ; tous les paramètres réaffichés ; mastic appliqué avec résine UV autour des puces mémoire et du cœur | 3 | réparée | [PJmwQ6q3Zh0](https://www.youtube.com/watch?v=PJmwQ6q3Zh0) |
| NWR-081 | EVGA GTX 980 Classified Kingpin | Erreurs mémoire sur D0 selon le propriétaire | Puce mémoire D0 (Samsung) défectueuse/ébréchée | D0 remplacée par une puce fournie par le client ; MODS plus rapide, sans erreur | 3 | réparée | [r6Vr1yclNhQ](https://www.youtube.com/watch?v=r6Vr1yclNhQ) |
| NWR-082 | Gigabyte Aorus RTX 4090 | Client : connecteur fondu et composants arrachés ; refroidisseur très tordu, ailette de ventilateur cassée, une broche de connecteur enfoncée | Driver MOSFET en court-circuit puis cœur mort | Aucune (cœur mort) | 5 | non réparable | [NyQNwBMLKyg](https://www.youtube.com/watch?v=NyQNwBMLKyg) |
| NWR-083 | Gigabyte RTX 4070 Ti Super Windforce (10e de 10 cartes abîmées en transport) | Flèche RMA : condensateurs arrachés au dos ; légère torsion de la carte | Dommage d'expédition : condensateurs arrachés et pads arrachés sous la mémoire A1 | Condensateurs remplacés ; pads réparés ; cœur et mémoire rebillés ; poste | 4 | réparée | [9Tfts8yFW38](https://www.youtube.com/watch?v=9Tfts8yFW38) |

## Notes par cas

### NWR-001 : Zotac RTX 5090

- **Vidéo** : [Why did this Zotac 5090 emit smoke ?](https://www.youtube.com/watch?v=FNO89k7qKVM) (publiée le 15/12/2026, 336 s, 46013 vues)
- **Famille** : RTX 50 (Blackwell)
- **Symptôme** : A émis de la fumée
- **Diagnostic** :
  - Inspection au microscope : zone fondue/explosée, connecteur OK
  - Court-circuit franc sur le 12 V et court-circuit sur la mémoire
  - Injection de tension dans la bobine 12 V pour localiser le composant en court-circuit
  - Vérification des MOSFET mémoire à l'oscilloscope
- **Outils** : microscope, multimètre (résistance), injection de tension, oscilloscope
- **Mesures clés** : Court-circuit franc 12 V; Court-circuit sur le rail mémoire
- **Cause** : Un driver MOSFET en court-circuit, responsable à la fois du court-circuit 12 V et du court-circuit mémoire
- **Réparation** : Remplacement du driver MOSFET (les deux courts-circuits disparaissent) ; un MOSFET mémoire chauffant différemment remplacé par précaution ; condensateurs reposés
- **Résultat** : réparée
- **Difficulté (estimation)** : 3/5
- **Risques / sécurité** : Carte qui a fumé : composants brûlés, risque de court-circuit résiduel si on la remet sous tension sans vérifier
- **Astuces** : Un seul driver MOSFET en court-circuit peut court-circuiter deux rails à la fois

### NWR-002 : Asus ROG Strix RTX 3090

- **Vidéo** : [Asus Strix 3090 NO DETECT repair](https://www.youtube.com/watch?v=4N5iT1xBfnk) (publiée le 06/12/2026, 619 s, 54112 vues)
- **Famille** : RTX 30 (Ampere)
- **Symptôme** : Non détectée (no detect)
- **Diagnostic** :
  - Carte déjà passée au four/reflow (autocollant jauni, cœur noirci)
  - Consomme un courant correct ; changer de BIOS n'aide pas
  - PEX 6 ohms : normal ; lectures en mode diode 0,8 : OK
  - Tension PEX absente alors que 1,8 V, 12 V, mémoire et cœur sont présents
  - Régulateur PEX GS9216 : enable (broche 2) 3,3 V, VCC 5 V, VIN 12 V, sortie 0, pas en court-circuit -> puce morte
- **Outils** : multimètre (résistance, mode diode, tension), fer/air chaud pour remplacer la puce
- **Mesures clés** : PEX 6 ohms (normal); Mode diode 0,8 (OK); GS9216 : enable 3,3 V, VCC 5 V, VIN 12 V, sortie 0 V; Après remplacement : 1 V après la bobine
- **Cause** : Régulateur PEX GS9216 mort (pas en court-circuit, simplement sans sortie)
- **Réparation** : Remplacement du GS9216
- **Résultat** : réparée
- **Difficulté (estimation)** : 3/5
- **Risques / sécurité** : Reflow/four déjà tenté : soudures fragilisées
- **Astuces** : Le reflow est la pire réparation pour les cartes modernes sans plomb; Une puce peut être morte sans être en court-circuit : vérifier enable, VCC, VIN puis la sortie

### NWR-003 : Asus TUF RTX 4070 Ti

- **Vidéo** : [ASUS TUF 4070Ti no display repair](https://www.youtube.com/watch?v=BOA53YdTRM0) (publiée le 05/10/2026, 370 s, 32247 vues)
- **Famille** : RTX 40 (Ada)
- **Symptôme** : Pas d'affichage, ne consomme pas de courant
- **Diagnostic** :
  - Flaque de liquide sur la carte
  - Deux résistances 0 ohm (qui servent de fusibles, format 0603) grillées
  - Le 5 V ne passe pas à travers
  - Après remplacement : ~1 A, vérification des 4 étages d'alimentation à l'oscilloscope OK, PEX présent
- **Outils** : microscope, multimètre, air chaud + flux, oscilloscope
- **Mesures clés** : ~1 A après réparation; PEX présent
- **Cause** : Dégât liquide : deux résistances 0 ohm faisant office de fusibles grillées
- **Réparation** : Remplacement des deux résistances 0 ohm
- **Résultat** : réparée
- **Difficulté (estimation)** : 2/5
- **Risques / sécurité** : Résidus de liquide : corrosion
- **Astuces** : Les résistances 0 ohm servent souvent de fusibles ; les vérifier quand un rail ne passe pas

### NWR-004 : EVGA GTX 980 Ti Kingpin

- **Vidéo** : [EVGA 980Ti Kingpin repair. PC wont power on with the GPU](https://www.youtube.com/watch?v=Ikv48DAdIoo) (publiée le 24/06/2026, 312 s, 21833 vues)
- **Famille** : GTX 900 (Maxwell)
- **Symptôme** : Le PC ne s'allume pas avec la carte ; 12 V en court-circuit au slot
- **Diagnostic** :
  - Gouttes de soudure (tentative de shunt mod), résistance remplacée par une goutte de soudure
  - Injection de tension ; sortie du rail mise à la masse pour la protéger
  - Injection de plus de tension/courant -> driver MOSFET défectueux avec un petit trou
  - Image thermique : MOSFET chauffant inégalement ; bruit à l'oscilloscope, deux driver MOSFET ne fonctionnent pas
  - Tensions des doubleurs OK ; PWM du contrôleur 'moche'
- **Outils** : injection de tension, caméra thermique, oscilloscope, air chaud
- **Mesures clés** : 12 V en court-circuit au slot PCIe
- **Cause** : Driver MOSFET claqué (trou) ; contrôleur PWM avec soudures défaillantes
- **Réparation** : Remplacement du driver MOSFET ; reflow des broches du contrôleur -> signaux bons
- **Résultat** : réparée
- **Difficulté (estimation)** : 3/5
- **Risques / sécurité** : Shunt mod artisanal : gouttes de soudure pouvant court-circuiter
- **Astuces** : Mettre la sortie du rail à la masse pendant l'injection protège les circuits en aval

### NWR-005 : RTX 4090 (Asus, 'capacitor plague')

- **Vidéo** : [Asus capacitor plague is affecting not only laptops but  graphics cards too](https://www.youtube.com/watch?v=0cA1hO7WV3E) (publiée le 28/07/2026, 822 s, 75493 vues)
- **Famille** : RTX 40 (Ada)
- **Symptôme** : Ne s'allume pas, 0,25 A
- **Diagnostic** :
  - Court-circuit sur le 5 V
  - Injection dans la bobine 5 V -> condensateur en court-circuit (brun) repéré à la caméra thermique/macro
  - Condensateur retiré avec aide de l'air chaud
  - Court-circuit disparu, 1,8 A mais pas de PEX ; condensateur fissuré retiré
  - Troisième condensateur en court-circuit reliant le 12 V à la masse retiré
  - PEX toujours absent, pas de VIN -> fusible au dos grillé
- **Outils** : injection de tension, caméra thermique, air chaud, fer
- **Mesures clés** : 0,25 A au départ; 5 V en court-circuit; 1,8 A après retrait du premier condensateur
- **Cause** : Condensateurs en court-circuit/fissurés (problème de condensateurs Asus) et fusible PEX au dos grillé
- **Réparation** : Retrait/remplacement des condensateurs défectueux (trois) ; remplacement du fusible PEX par un fusible 4 A
- **Résultat** : réparée
- **Difficulté (estimation)** : 3/5
- **Risques / sécurité** : Fer à 500 °C sur un condensateur relié à la masse : éviter, utiliser l'air chaud
- **Astuces** : Un condensateur en court-circuit peut relier deux rails ; après avoir levé un court-circuit, revérifier tous les rails

### NWR-006 : Nvidia RTX PRO 4000 Blackwell

- **Vidéo** : [RTX PRO 4000 repair. Sometimes it will post, sometimes it crashes](https://www.youtube.com/watch?v=JMNjc7WkNBg) (publiée le 30/08/2026, 558 s, 47997 vues)
- **Famille** : RTX PRO Blackwell (pro)
- **Symptôme** : Poste parfois, erreur 43, plantages/gels en test
- **Diagnostic** :
  - Test mémoire : pas de problème mémoire
  - Soupçon de microfissure sous le cœur
- **Outils** : test mémoire (MODS/MATS), station de reballing
- **Mesures clés** : non précisé
- **Cause** : Microfissure suspectée sous le cœur (non confirmée visuellement dans la transcription)
- **Réparation** : Cœur retiré et rebillé
- **Résultat** : partielle / résultat final non montré
- **Difficulté (estimation)** : 4/5
- **Risques / sécurité** : Reballing : chaleur, pads arrachés
- **Astuces** : Quand le test mémoire ne montre rien et que la carte poste par intermittence, suspecter le cœur

### NWR-007 : Asus Prime RTX 5070 Ti (transcrit « 570 Ti », incertain)

- **Vidéo** : [This GPU did not last 2 months](https://www.youtube.com/watch?v=K46yfO3hbRs) (publiée le 25/09/2026, 786 s, 54017 vues)
- **Famille** : RTX 50 (Blackwell)
- **Symptôme** : Fuite d'eau ; pas d'alimentation, faible courant
- **Diagnostic** :
  - Caméra thermique : buck converter 5 V qui chauffe à cause d'une résistance corrodée sur l'enable
  - Rail 5 V en court-circuit
  - Injection ~1,3 V -> puce de séquence UP0132Q qui brille
  - Retrait avec préchauffage par le dessous (gros plan de masse)
  - Corrosion sur une broche de driver MOSFET -> reflow avec flux
- **Outils** : caméra thermique, injection de tension, préchauffeur, air chaud, flux
- **Mesures clés** : Rail 5 V en court-circuit; Injection ~1,3 V
- **Cause** : Dégât d'eau/corrosion : puce de séquence UP0132Q en court-circuit, résistance d'enable corrodée
- **Réparation** : Remplacement de la UP0132Q ; reflow de la broche corrodée du driver MOSFET ; 1,2 V et PEX reviennent
- **Résultat** : réparée
- **Difficulté (estimation)** : 3/5
- **Risques / sécurité** : Corrosion : peut réapparaître ; préchauffage pour ne pas arracher les pads
- **Astuces** : Carte sœur : buck converter 1,2 V en court-circuit, remplacé

### NWR-008 : RTX A6000 (HP) + RTX 6000 Ada

- **Vidéo** : [RTX A6000 and RTX 6000 Ada common problem](https://www.youtube.com/watch?v=6SsCilVBFc8) (publiée le 19/08/2026, 755 s, 20947 vues)
- **Famille** : RTX pro (Ampere/Ada)
- **Symptôme** : A6000 non détectée ; RTX 6000 Ada qui scintille
- **Diagnostic** :
  - Les deux cartes fonctionnent sur son banc
  - A6000 à 0,16 A au début parce que le câble d'alimentation n'était pas bien branché (mauvais diagnostic)
  - Testeur de lignes de données : toutes présentes
  - Soupçonne des risers défectueux
- **Outils** : testeur de lignes de données, alimentation de banc
- **Mesures clés** : 0,16 A avec câble mal branché
- **Cause** : Aucune panne trouvée sur les cartes ; câble d'alimentation mal branché / risers suspects
- **Réparation** : Aucune réparation ; conseil d'essayer un autre PC/riser
- **Résultat** : aucune panne trouvée
- **Difficulté (estimation)** : 1/5
- **Risques / sécurité** : Pads collants : démonter la carte peut arracher des composants
- **Astuces** : Avant d'envoyer une carte, tester sur un autre PC ou avec un autre riser et vérifier les câbles

### NWR-009 : Gigabyte RTX 4080

- **Vidéo** : [How can RTX 4080 get damaged like this ?](https://www.youtube.com/watch?v=MOp596LwYOI) (publiée le 03/12/2026, 864 s, 48789 vues)
- **Famille** : RTX 40 (Ada)
- **Symptôme** : Condensateur arraché selon le client ; pas d'alimentation, juste un petit pic
- **Diagnostic** :
  - 5 V absent
  - Bobine 5 V arrachée et plusieurs condensateurs arrachés (820 µF 2,5 V x3, 270 µF 16 V) : quelque chose a été enfoncé entre le refroidisseur et la carte
  - Pas de court-circuit (PEX 30 ohms, mémoire 120-140)
- **Outils** : microscope, multimètre, air chaud
- **Mesures clés** : PEX 30 ohms; Mémoire 120-140; 1,7 A après réparation
- **Cause** : Dommage physique : bobine 5 V et condensateurs arrachés
- **Réparation** : Remplacement de la bobine et des condensateurs ; 1,8 V/mémoire/cœur présents
- **Résultat** : réparée
- **Difficulté (estimation)** : 2/5
- **Risques / sécurité** : Chambre à vapeur défaillante (écart de 20 °C) : surchauffe
- **Astuces** : Problème secondaire : chambre à vapeur à remplacer

### NWR-010 : Asus Strix (modèle non précisé dans la transcription)

- **Vidéo** : [Is it possible for every memory chip die on a graphics card ?](https://www.youtube.com/watch?v=Wcx5F9WKeAE) (publiée le 15/09/2026, 918 s, 41991 vues)
- **Famille** : non précisé
- **Symptôme** : Erreurs au test mémoire sur TOUS les canaux
- **Diagnostic** :
  - Après changement de refroidissement/pads par le propriétaire (pads trop épais, pads manquants)
  - Microscope : résistance de strap arrachée (pull-down 100k qui configure capacité et marque de la mémoire)
  - Résistance abîmée près d'un trou de fixation = 10k power-good du 5 V
- **Outils** : microscope, air chaud
- **Mesures clés** : Strap 100k; 10k power-good 5 V
- **Cause** : Résistance de strap arrachée (configuration mémoire) et résistance power-good 5 V abîmée
- **Réparation** : Remplacement des deux résistances (aide à l'air chaud)
- **Résultat** : résultat non indiqué
- **Difficulté (estimation)** : 3/5
- **Risques / sécurité** : Pads trop épais : mauvais contact, flexion
- **Astuces** : Inspecter autour des trous de fixation : composants souvent arrachés (dégâts de waterblock)

### NWR-011 : RTX 3080 Ti

- **Vidéo** : [3080Ti with a hidden capacitor problem](https://www.youtube.com/watch?v=fJwvEIgEkFQ) (publiée le 30/07/2026, 505 s, 18707 vues)
- **Famille** : RTX 30 (Ampere)
- **Symptôme** : Venue pour changer un ventilateur ; sous charge le PCIe Gen3 tombe en Gen1, puis non détectée sur une carte mère (Maximus) mais détectée sur des cartes plus anciennes
- **Diagnostic** :
  - Détectée via riser x1 mais PAS via riser inversé -> 16e ligne de données
  - Lignes de données/condensateurs mesurés OK (chute de tension, capacité)
- **Outils** : riser x1 / riser inversé, multimètre
- **Mesures clés** : non précisé
- **Cause** : Condensateur défectueux sur la 16e ligne de données PCIe
- **Réparation** : Remplacement du condensateur -> fonctionne en x16 Gen3
- **Résultat** : réparée
- **Difficulté (estimation)** : 3/5
- **Risques / sécurité** : non précisé
- **Astuces** : Tester dans un slot x8, avec un riser x1 ou un riser inversé pour isoler les lignes de données

### NWR-012 : Nvidia CMP 170HX (minage/datacenter, HBM)

- **Vidéo** : [Nvidia CMP-170HX no detect repair](https://www.youtube.com/watch?v=eAIKS9Sle0s) (publiée le 28/11/2026, 865 s, 45999 vues)
- **Famille** : Datacenter / mining (Ampere)
- **Symptôme** : Non détectée
- **Diagnostic** :
  - 0,5 A (trop bas) ; déjà ouverte, marques X orange
  - Résistances : bobines plusieurs kohms, 800 ohms, mémoire ~3,2 ohms
  - Sous tension : tension cœur absente (mémoire 1,2 V HBM présente, 5 V présent)
  - Rayure au dos -> U-gate qui active le cœur arraché
- **Outils** : multimètre, microscope, caméra thermique
- **Mesures clés** : 0,5 A; Mémoire ~3,2 ohms; Après réparation 1,46 A
- **Cause** : U-gate d'activation du cœur arraché
- **Réparation** : Remplacement du U-gate (référence différente, même fonction) ; tous les étages fonctionnent
- **Résultat** : réparée
- **Difficulté (estimation)** : 2/5
- **Risques / sécurité** : non précisé
- **Astuces** : Un courant très faible avec tension cœur absente : chercher le signal d'activation (U-gate)

### NWR-013 : MSI RTX 3080

- **Vidéo** : [Rare and easy to fix reason for your GPU not posting (Error code 43)](https://www.youtube.com/watch?v=p5-XHB6m-PY) (publiée le 22/11/2026, 858 s, 52131 vues)
- **Famille** : RTX 30 (Ampere)
- **Symptôme** : Erreur 43 / erreurs mémoire sur B0 (puce du milieu)
- **Diagnostic** :
  - Comparer les résistances de la puce suspecte avec ses voisines : voisines 360 ohms, la mauvaise 6K
- **Outils** : multimètre, fer à petite panne, soudure au plomb
- **Mesures clés** : Voisines 360 ohms; Résistance défectueuse 6K
- **Cause** : Résistance défectueuse associée à la puce mémoire B0
- **Réparation** : Remplacement de la résistance
- **Résultat** : réparée
- **Difficulté (estimation)** : 2/5
- **Risques / sécurité** : Silicone des pads qui s'infiltre par les perforations : le reflow aggrave
- **Astuces** : Puces du milieu : vérifier les résistances avant de reballer ; puces de coin : souvent reball; Cas précédent MSI 3070 Ti : résistances de détection de masse (normalement 100 ohms) à ~0 ; canal désactivé

### NWR-014 : Inno3D iChill RTX 4090 (waterblock d'usine)

- **Vidéo** : [I fixed a RTX 4090 on Thanks Giving. What did you do, eat a turkey ?](https://www.youtube.com/watch?v=sSk1jMhqd7w) (publiée le 26/11/2026, 954 s, 38848 vues)
- **Famille** : RTX 40 (Ada)
- **Symptôme** : Morte
- **Diagnostic** :
  - Pads silicone qui fuient, résidu/corrosion sur le buck converter 1,8 V au dos
  - Résistances : PEX 35, mémoire/NVVDD/MSVDD/5 V/12 V/3,3 V bonnes
- **Outils** : multimètre, préchauffeur, air chaud, nettoyant contact + brosse
- **Mesures clés** : PEX 35; 1,5 A après réparation
- **Cause** : Buck converter 1,8 V AOZ2261N au dos corrodé/défaillant
- **Réparation** : Remplacement du AOZ2261N avec préchauffage d'une grande zone ; résidu silicone empêchant l'étamage nettoyé
- **Résultat** : réparée
- **Difficulté (estimation)** : 3/5
- **Risques / sécurité** : Silicone des pads : empêche l'étamage et s'infiltre sous les puces
- **Astuces** : Le flux aide le transfert de chaleur

### NWR-015 : RTX 5090 (Gigabyte, mastic thermique)

- **Vidéo** : [Two repair shops failed to fix this 5090](https://www.youtube.com/watch?v=vkSna4cbLwg) (publiée le 11/08/2026, 616 s, 60603 vues)
- **Famille** : RTX 50 (Blackwell)
- **Symptôme** : Écran noir, deux ateliers ont échoué
- **Diagnostic** :
  - ~3,16 A (alimentation OK)
  - Test mémoire : erreurs D1, E, F2
  - Client mentionne du métal liquide
  - Excès de mastic thermique
- **Outils** : couteau plat/cure-dent dentaire, bain de kérosène, brosse, air comprimé, bain à ultrasons, nettoyant contact
- **Mesures clés** : ~3,16 A
- **Cause** : Mastic thermique en excès ; après nettoyage, switch BIOS encrassé empêchant le post
- **Réparation** : Nettoyage du mastic (kérosène, ultrasons) ; nettoyage/actionnement du switch BIOS -> poste sur les deux positions
- **Résultat** : réparée
- **Difficulté (estimation)** : 2/5
- **Risques / sécurité** : Kérosène : inflammable ; métal liquide conducteur
- **Astuces** : Selon lui, ~80 % des réparations sont liées à la mémoire; Un switch BIOS sale peut empêcher le post

### NWR-016 : EVGA RTX 3090 Kingpin

- **Vidéo** : [EVGA 3090 KINGPIN repair (does not post)](https://www.youtube.com/watch?v=LVakanQD9gc) (publiée le 02/11/2026, 1143 s, 38595 vues)
- **Famille** : RTX 30 (Ampere)
- **Symptôme** : Ne poste pas, ne consomme presque rien
- **Diagnostic** :
  - Vis d'usine trop serrée, backplate abîmée
  - Vérification 12 V, shunts, fusible -> fusible grillé
  - Puis court-circuit sur le 12 V
  - Injection dans le shunt + caméra thermique -> condensateur claqué
  - Ensuite testeur de lignes de données : pas toutes les LED -> condensateurs arrachés en bas (backplate retirée sans enlever une vis cachée)
- **Outils** : multimètre, injection de tension, caméra thermique, capacimètre, testeur de lignes de données
- **Mesures clés** : Fusible 8 A d'origine; Condensateurs 22 µF x4, 100 nF, 1 µF; 2,4 A après réparation
- **Cause** : Fusible grillé puis condensateur claqué en court-circuit ; condensateurs de lignes de données arrachés
- **Réparation** : Fusible remplacé (par un 10 A) ; condensateurs rouillés/oxydés remplacés depuis un donneur EVGA ; condensateurs de lignes de données remplacés
- **Résultat** : partielle / résultat final non montré
- **Difficulté (estimation)** : 3/5
- **Risques / sécurité** : Vis cachées : arracher la backplate peut arracher des composants
- **Astuces** : Mesurer la valeur des condensateurs donneurs au capacimètre

### NWR-017 : EVGA RTX 3090

- **Vidéo** : [RTX 3090 EVGAs finest point of failure fixed (as usual)](https://www.youtube.com/watch?v=bBLaPBWTyfc) (publiée le 08/12/2026, 1214 s, 35841 vues)
- **Famille** : RTX 30 (Ampere)
- **Symptôme** : Mod en cuivre ; fumée blanche selon le client
- **Diagnostic** :
  - Mod cuivre retiré (pâte sèche)
  - Résistances mémoire/1,8/PEX/5 V/12 V/fusibles OK
  - Puce grillée trouvée (origine de la fumée)
  - 3,3 V à 32 ohms
  - Puce grillée retirée (emporte une piste), 3,3 V toujours bas
  - Injection 3,3 V + caméra thermique -> microcontrôleur LED/ventilateurs grillé aussi
- **Outils** : multimètre, injection de tension, caméra thermique, air chaud, outil de flash MCU EVGA
- **Mesures clés** : 3,3 V 32 ohms avant; 3,3 V 3,5 kohms après
- **Cause** : Puce grillée et microcontrôleur LED/ventilateurs grillé
- **Réparation** : Remplacement des deux puces ; piste réparée par fil ; flash MCU échoue avec puces neuves suspectées fausses -> contrôleur d'un donneur EVGA 3060 Ti ; reset des défauts Precision X
- **Résultat** : réparée
- **Difficulté (estimation)** : 4/5
- **Risques / sécurité** : Puces firmware : ne pas surchauffer ; puces neuves possiblement fausses
- **Astuces** : Un rail à résistance anormalement basse sans court-circuit franc : injecter et regarder à la caméra thermique

### NWR-018 : Zephyr RTX 4070 (rose)

- **Vidéo** : [Why this Zephyr RTX 4070 died so soon ?](https://www.youtube.com/watch?v=dr3ynNJgHTo) (publiée le 17/11/2026, 1507 s, 47616 vues)
- **Famille** : RTX 40 (Ada)
- **Symptôme** : Ventilateurs à 100 %, bip d'erreur mémoire
- **Diagnostic** :
  - Pré-vérification courts-circuits : broches 12 V PCIe, 3,3 V (4e broche à gauche de l'encoche), bobines : rien
  - ~1,2 A
  - Test mémoire : erreurs sur la puce C1 (milieu, pas un coin)
  - Microscope propre, pas de reflow ni métal liquide
- **Outils** : multimètre, test mémoire, air chaud, support de carte, flux
- **Mesures clés** : ~1,2 A; Résistance mémoire 50-80 (OK)
- **Cause** : Puce mémoire C1 défectueuse (puces Micron GDDR6X D8BZC de 2 Go notées comme mourant sur les 40)
- **Réparation** : Remplacement de la puce mémoire C1
- **Résultat** : réparée
- **Difficulté (estimation)** : 3/5
- **Risques / sécurité** : Air chaud : composants voisins
- **Astuces** : Règle des pads : cuivre du refroidisseur et métal autour sur le même plan -> pads 2 mm ; driver MOSFET 0,25 mm plus bas -> 2,25 mm

### NWR-019 : Sapphire RX 7900 XTX Gaming OC

- **Vidéo** : [AMD 7900xtx dropped and no longer works](https://www.youtube.com/watch?v=6UzehYqv7n0) (publiée le 13/09/2026, 1215 s, 99523 vues)
- **Famille** : AMD RX 7000 (RDNA3)
- **Symptôme** : Tombée, morte
- **Diagnostic** :
  - Pic ~0,4-0,5 A
  - Caméra thermique : rien ne brille à l'avant
  - Fusibles OK, rail 0,75 V en court-circuit
  - Injection 1 V (2 A) + caméra thermique au dos -> condensateur qui chauffe
  - 3 composants arrachés au dos
- **Outils** : alimentation de banc, injection de tension, caméra thermique, fer petite panne, flux
- **Mesures clés** : ~0,4-0,5 A; Rail 0,75 V en court-circuit; Après réparation 0,75 V à 40-50 ohms
- **Cause** : Chute : condensateur en court-circuit et composants arrachés au dos
- **Réparation** : Retrait du condensateur en court-circuit ; petits condensateurs remplacés depuis un donneur ; tensions 0,75, VPP, 1,8, SoC, mémoire, VDDC présentes
- **Résultat** : réparée
- **Difficulté (estimation)** : 3/5
- **Risques / sécurité** : Le cœur derrière absorbe la chaleur : difficile de souder
- **Astuces** : Plus tard bloquée en x4 : testeur de lignes OK -> riser défectueux

### NWR-020 : Nvidia RTX A6000

- **Vidéo** : [RTX A6000 sent to the wrong repair shop to do more damage](https://www.youtube.com/watch?v=6zL6HVc_2JA) (publiée le 27/10/2026, 984 s, 52043 vues)
- **Famille** : RTX pro (Ampere)
- **Symptôme** : Atelier précédent n'arrivait pas à lire le VBIOS ; non détectée, la carte mère se plaint du BIOS
- **Diagnostic** :
  - Mal emballée pour l'expédition
  - ~1,7-1,8 A
  - Nombreuses résistances arrachées près de la puce BIOS (probablement en ouvrant la carte)
  - Valeurs mesurées sur une carte donneuse : 33 ohms, 33 ohms, 2,2k
- **Outils** : microscope, multimètre, carte donneuse, air chaud
- **Mesures clés** : ~1,7-1,8 A; 33 ohms, 33 ohms, 2,2k
- **Cause** : Résistances arrachées près de la puce BIOS
- **Réparation** : Remplacement des résistances
- **Résultat** : réparée
- **Difficulté (estimation)** : 2/5
- **Risques / sécurité** : Chambre à vapeur décollée, hotspot monte lentement à 100 °C
- **Astuces** : Les pads qui fuient du silicone causent des problèmes de connexion sous les puces mémoire nécessitant un reball

### NWR-021 : MSI RTX 2080 Ti Lightning

- **Vidéo** : [MSI 2080Ti Lightning repair gone wrong](https://www.youtube.com/watch?v=9VmZVgqWtzQ) (publiée le 14/10/2026, 1331 s, 87805 vues)
- **Famille** : RTX 20 (Turing)
- **Symptôme** : Artefacts
- **Diagnostic** :
  - ~2 A avec ventilateurs/LCD
  - Test mémoire : erreurs C0 et F0 (constantes)
  - Mémoire Samsung ; traces de reflow/reball précédent, flux sous le cœur
  - Une puce brunie/gonflée (cuite à mort)
  - Reball du cœur et des puces, puce morte remplacée
  - L'erreur revient sur C0 (suit la puce)
  - Switch BIOS oxydé -> plainte BIOS, puces mémoire ne brillent pas à la caméra thermique -> switch actionné
  - Comparaison des résistances : attendu 120 ohms, une pull-down à ~800 ohms
- **Outils** : test mémoire, station de reballing, caméra thermique, multimètre
- **Mesures clés** : ~2 A; Pull-down attendu 120 ohms, mesuré ~800 ohms
- **Cause** : Puce mémoire morte et résistance pull-down défectueuse ; switch BIOS oxydé
- **Réparation** : Reball, remplacement de la puce Samsung 1 Go, remplacement de la résistance par 120 ohms ; test mémoire réussi
- **Résultat** : réparée
- **Difficulté (estimation)** : 4/5
- **Risques / sécurité** : Reflow/cuisson : puces mémoire abîmées
- **Astuces** : Si l'erreur suit la puce quand on la déplace, c'est la puce

### NWR-022 : Nvidia RTX PRO 6000 Blackwell

- **Vidéo** : [Yet Another RTX 6000 PRO killed by waterblock](https://www.youtube.com/watch?v=2Q2-MpMRYuA) (publiée le 08/10/2026, 1212 s, 36198 vues)
- **Famille** : RTX PRO Blackwell (pro)
- **Symptôme** : Tuée par un waterblock ; bobine arrachée selon le client
- **Diagnostic** :
  - Bobine cassée (pattes cassées)
  - Deux condensateurs de filtrage arrachés avec pads abîmés
  - Résistances : mémoire 4,5, 12 V, 3,3, 1,8, 1,2, PEX, 5 V OK
  - Caméra thermique : toutes les bobines/étages fonctionnent
- **Outils** : microscope, préchauffeur, multimètre, caméra thermique, ultrasons/kérosène
- **Mesures clés** : Mémoire 4,5 ohms
- **Cause** : Pression du waterblock : bobine et condensateurs arrachés
- **Réparation** : Bobine remplacée (préchauffage par le dessous), condensateurs remplacés depuis un donneur
- **Résultat** : réparée
- **Difficulté (estimation)** : 3/5
- **Risques / sécurité** : Beaucoup de cuivre : préchauffer
- **Astuces** : Ensuite ~90 °C / hotspot ~100 °C, mémoire arrière plus chaude -> nouveaux pads

### NWR-023 : Nvidia A40 (Tesla, 48 Go)

- **Vidéo** : [Nvidia A40 TESLA repair](https://www.youtube.com/watch?v=8gYMsbAeQq8) (publiée le 01/11/2026, 1862 s, 57511 vues)
- **Famille** : Datacenter / mining (Ampere)
- **Symptôme** : Le système ne démarre pas avec la carte branchée ; pas d'alimentation
- **Diagnostic** :
  - Dégât d'expédition/physique ; pas de fusibles 12 V
  - Résistances : 1,8 OK, PEX 3 ohms, mémoire 6 ohms (Samsung normal), 5/12/3,3 OK
  - Lignes de données vérifiées
  - 1,8 présent avec power good, mais PEX, mémoire et cœur absents
  - Soupçon de driver MOSFET à moitié mort faisant couper le contrôleur
  - Contrôleur MPS 2886B lu via fils soudés + dongle MPS : alertes de surchauffe, aucune phase identifiée
  - Driver MOSFET déconnectés un par un de la résistance TMON -> la caméra thermique révèle un driver MOSFET défectueux
- **Outils** : multimètre, testeur de lignes de données, caméra thermique, dongle MPS, oscilloscope
- **Mesures clés** : PEX 3 ohms; Mémoire 6 ohms; ~2 A après réparation
- **Cause** : Driver MOSFET défectueux provoquant l'arrêt du contrôleur
- **Réparation** : Remplacement du driver MOSFET ; signal propre à l'oscilloscope ; détectée
- **Résultat** : réparée
- **Difficulté (estimation)** : 4/5
- **Risques / sécurité** : Pads collants : chauffer la carte pour séparer
- **Astuces** : Isoler un driver MOSFET défaillant en le déconnectant de la ligne TMON un par un

### NWR-024 : MSI RTX 5090 Vanguard

- **Vidéo** : [What killed this MSI 5090 Vanguard ?](https://www.youtube.com/watch?v=IqRT_ApVlx4) (publiée le 01/09/2026, 1611 s, 138283 vues)
- **Famille** : RTX 50 (Blackwell)
- **Symptôme** : Ne fonctionne pas, pas d'alimentation (~0,5 A)
- **Diagnostic** :
  - Un an en waterblock, métal liquide mentionné
  - Résistances : fusibles, bobines, PEX, mémoire, 5 V, 12 V, 3,3 V OK ; lignes de données OK
  - Broche abîmée dans le connecteur d'alimentation -> connecteur remplacé, toujours pas d'alimentation
  - Enable du buck converter tiré à la masse
  - Séquence suivie avec boardview : power good absent, séquence 3,3 V absente
  - Power good isolé en soulevant une résistance ; injection 1 V + caméra thermique
  - Puce de séquence 3,3 V foncée (a chauffé) -> défectueuse
- **Outils** : multimètre, boardview, injection de tension, caméra thermique, air chaud
- **Mesures clés** : ~0,5 A; Injection 1 V
- **Cause** : Puce de séquence 3,3 V défectueuse (et connecteur abîmé)
- **Réparation** : Connecteur remplacé ; puce de séquence 3,3 V remplacée depuis un donneur Gigabyte (soudure au plomb) ; power good, mémoire, 1,2/cœur reviennent
- **Résultat** : réparée
- **Difficulté (estimation)** : 4/5
- **Risques / sécurité** : Métal liquide conducteur
- **Astuces** : Pas de schémas pour les MSI série 50

### NWR-025 : RTX 5070 Ti

- **Vidéo** : [How to repair cracked graphics card](https://www.youtube.com/watch?v=eefe7j0TWqk) (publiée le 14/09/2026, 1285 s, 44871 vues)
- **Famille** : RTX 50 (Blackwell)
- **Symptôme** : PCB fissuré, la carte ne s'allume pas
- **Diagnostic** :
  - Seul le 5 V présent, 1,8, 1,2 et PEX absents
  - Fissure visible des deux côtés
  - Meulage couche par couche, capture d'écran de chaque couche pour reconstruire les pistes coupées
- **Outils** : meule/grattoir, masque UV, fils de pontage 35/40 AWG, microscope, caméra thermique
- **Mesures clés** : Courts-circuits vérifiés : 1,8, 1,2, 5, 12, 3,3, PEX OK; 0,1 A au début puis s'allume
- **Cause** : Pistes internes coupées par la fissure du PCB
- **Réparation** : Reconstruction des pistes par fils de pontage (35 AWG alimentation, 40 AWG signal), masque UV pour isoler les plans internes ; image ; test à froid au réfrigérateur OK
- **Résultat** : réparée
- **Difficulté (estimation)** : 5/5
- **Risques / sécurité** : Poussière de cuivre conductrice ; alcool comme fluide de coupe
- **Astuces** : Photographier chaque couche pour savoir quelles pistes reconnecter

### NWR-026 : Asus RTX 5090

- **Vidéo** : [Asus 5090 half fixed from another shop](https://www.youtube.com/watch?v=gas6Vbbhcpg) (publiée le 20/10/2026, 1450 s, 47937 vues)
- **Famille** : RTX 50 (Blackwell)
- **Symptôme** : À moitié réparée par un autre atelier : carte d'origine fissurée, cœur transplanté sur une carte donneuse, puces mémoire retirées et envoyées en vrac
- **Diagnostic** :
  - Cœur pas en court-circuit (MSVDD/NVVDD), mémoire, PEX, 1,8, 1,2 OK
  - Pads arrachés sous la mémoire
  - Détectée, erreurs mémoire sur tous les canaux (pas de puces)
- **Outils** : microscope, réparation de pads, masque, caméra thermique, station de reballing, ultrasons
- **Mesures clés** : ~7 A
- **Cause** : Pads arrachés sous la mémoire et puces mémoire retirées
- **Réparation** : Réparation des pads ; puces mémoire nettoyées/rebillées et ressoudées ; poste ; panne ultérieure -> reflow + ultrasons ; problème de switch BIOS -> actionné, poste
- **Résultat** : réparée
- **Difficulté (estimation)** : 5/5
- **Risques / sécurité** : Ultrasons peuvent révéler des soudures à moitié faites
- **Astuces** : Vérifier la continuité d'un pad vers la masse pour savoir s'il est arraché

### NWR-027 : Asus ROG Strix RTX 2080

- **Vidéo** : [Asus HEROSHIMA](https://www.youtube.com/watch?v=kXWbkr2lqCQ) (publiée le 17/09/2026, 2857 s, 75149 vues)
- **Famille** : RTX 20 (Turing)
- **Symptôme** : Pas d'alimentation, ~0,25 A ; déjà massacrée (flux partout)
- **Diagnostic** :
  - Puce remplacée au dos (« steering chip »)
  - Piste abîmée réparée avec kit de réparation de pistes
  - Court-circuit sur une broche -> injection -> diode qui brille -> retirée, comparée à la voisine, remplacée depuis un donneur (vérifiée en mode diode)
  - Court-circuit disparu mais 0,2 A, tensions absentes
  - Injection -> puce de séquence 3,3 V UP132Q qui brille, séquence en court-circuit
  - Plus tard la carte consomme et révèle un driver MOSFET mort
  - Plus tard bloquée à 300 MHz
- **Outils** : injection de tension, caméra thermique, mode diode, kit réparation de pistes, air chaud
- **Mesures clés** : ~0,25 A; Après retrait UP132Q ~20k; 1,8 V ~370 ohms (bas); ~1 A après réparation
- **Cause** : Plusieurs défauts : diode en court-circuit, puce de séquence 3,3 V en court-circuit, driver MOSFET mort, puis puces de monitoring d'alimentation mortes
- **Réparation** : Diode, UP132Q (donneur 2080 Ti Strix) et driver MOSFET remplacés ; poste, test mémoire réussi ; ensuite les deux puces de monitoring au dos remplacées -> fréquence normale
- **Résultat** : réparée
- **Difficulté (estimation)** : 5/5
- **Risques / sécurité** : Puces donneuses elles-mêmes défectueuses
- **Astuces** : Fuir les ateliers qui font du reflow

### NWR-028 : Nvidia Tesla V100 32 Go (HBM2)

- **Vidéo** : [Datacenter GPU V100 TESLA 32GB repair](https://www.youtube.com/watch?v=lyZFIBEY_1k) (publiée le 25/07/2026, 1573 s, 61955 vues)
- **Famille** : Datacenter / mining (Volta)
- **Symptôme** : Connecteur d'alimentation manquant/retiré après manipulation précédente
- **Diagnostic** :
  - Identification du connecteur 8 broches type EPS/CPU en repérant la rangée de masse au multimètre
  - Piste de la broche sense vers le shunt cassée
  - Non détectée tant que branchée directement et 4G decoding activé ; erreur 10 jusqu'à désactivation du CSM
- **Outils** : multimètre, soudure basse température, préchauffeur, fil de pontage, résine/masque UV
- **Mesures clés** : ~1,8 A; Mémoire 1,37 V, 5, 12, 1,8, PEX 1 V
- **Cause** : Connecteur d'alimentation absent et piste sense cassée
- **Réparation** : Fils soudés directement dans les trous ; piste sense réparée par fil ; résine UV pour fixer et isoler ; réglages BIOS 4G decoding / CSM
- **Résultat** : réparée
- **Difficulté (estimation)** : 3/5
- **Risques / sécurité** : Fer à 500 °C : préférer le préchauffage
- **Astuces** : Une carte peut ne pas être détectée à cause d'un réglage BIOS (CSM, 4G decoding)

### NWR-029 : RTX 5090 Astral (titre) ; la transcription dit Asrock

- **Vidéo** : [5090 astral, killed by EXTREME OVERCLOCKING ?](https://www.youtube.com/watch?v=m8LOHRg81F0) (publiée le 07/11/2026, 835 s, 88444 vues)
- **Famille** : RTX 50 (Blackwell)
- **Symptôme** : Tuée par overclocking extrême selon le client ; shunt mods, fils, époxy
- **Diagnostic** :
  - Mods retirés pour tester en stock
  - Pas de court-circuit ; caméra thermique saine, ~5-6 A
  - Ne poste pas ; test mémoire erreur A0
  - Reball de la puce A0, erreur persiste sur le même canal -> reball du cœur, pad arraché trouvé dans un coin
- **Outils** : test mémoire, station de reballing, caméra thermique, boardview
- **Mesures clés** : ~5-6 A
- **Cause** : Pad arraché dans un coin sous le cœur
- **Réparation** : Reball du cœur ; poste après avoir rebranché les câbles (oxydation après cycle thermique) ; Heaven OK ; diode de protection surchauffe manquante sous l'époxy remplacée depuis un donneur
- **Résultat** : réparée
- **Difficulté (estimation)** : 4/5
- **Risques / sécurité** : Oxydation des contacts après chauffe
- **Astuces** : Si l'erreur reste sur le même canal après reball de la puce mémoire, regarder sous le cœur

### NWR-030 : EVGA RTX 3090

- **Vidéo** : [EVGA 3090 repair under warranty. What failed this time ?](https://www.youtube.com/watch?v=oR_U9jW2c54) (publiée le 27/08/2026, 1782 s, 89840 vues)
- **Famille** : RTX 30 (Ampere)
- **Symptôme** : Retour sous garantie ; perd l'alimentation par intermittence ; le 1,8 V se perdait
- **Diagnostic** :
  - Zone 5 V qui chauffe -> perte du 5 V
  - Tapoter la bobine -> perte de tension
  - Bobine remplacée ; perd encore l'alimentation sous charge/à chaud
  - Buck converter 5 V remplacé ; plus tard sortie 5 V seulement 2,5 V, pas de power good
  - VIN 12 V et résistances du diviseur de feedback vérifiés (dessoudées pour mesurer : 40k, ~14-16k) OK
- **Outils** : multimètre, air chaud, fer
- **Mesures clés** : Sortie 5 V à 2,5 V; Diviseur 40k et ~14-16k
- **Cause** : Bobine défaillante puis buck converter 5 V défectueux
- **Réparation** : Bobine remplacée ; buck converter remplacé par un neuf (chaleur douce) ; sortie 5 V
- **Résultat** : partielle / résultat final non montré
- **Difficulté (estimation)** : 3/5
- **Risques / sécurité** : Buck converter sensible à la chaleur
- **Astuces** : Dessouder les résistances pour les mesurer hors circuit

### NWR-031 : RTX 4080 Super OEM (Dell/HP)

- **Vidéo** : [OEM RTX 4080 Super with a factory defect](https://www.youtube.com/watch?v=oZlkXi1oAD8) (publiée le 25/11/2026, 1897 s, 40745 vues)
- **Famille** : RTX 40 (Ada)
- **Symptôme** : Ne s'allume pas (pic puis rien)
- **Diagnostic** :
  - Était en waterblock -> inspecter les trous de fixation
  - Dos : condensateur de filtrage cassé (pas en court-circuit, reposé)
  - Bosse dans le PCB près de la puce de monitoring US5650Q
  - Résistances 12 V Mohms, 5 V 2,7, cœur 0,3 ohm OK
  - 5 V, 1,2, 1,8 présents, pas de cœur
  - Caméra thermique : point qui brille dans la fissure
  - Creusé couche par couche avec captures, pistes internes brûlées
  - Driver-on tiré à la masse ; chaîne d'enable suivie ; injection 1,3 V sur l'enable
  - Piste cassée en surface par un condensateur arraché
- **Outils** : microscope, multimètre, caméra thermique, meulage, fil 0,02 mm, masque, injection de tension
- **Mesures clés** : 12 V Mohms; 5 V 2,7; Cœur 0,3 ohm; Injection 1,3 V -> ~1 A
- **Cause** : Pistes internes brûlées (défaut d'usine selon lui) et piste de surface cassée
- **Réparation** : Réparation des pistes internes au fil 0,02 mm + masque ; pontage ; réparation de la piste/pad de surface ; PEX revient
- **Résultat** : réparée
- **Difficulté (estimation)** : 5/5
- **Risques / sécurité** : Creuser le PCB peut couper d'autres pistes
- **Astuces** : Inspecter les trous de fixation sur les cartes qui ont eu un waterblock

### NWR-032 : Nvidia RTX A2000

- **Vidéo** : [Lets fix RTX A2000 and try for gaming](https://www.youtube.com/watch?v=v5r8ZbcRgK8) (publiée le 29/03/2026, 243 s, 16515 vues)
- **Famille** : RTX pro (Ampere)
- **Symptôme** : Non détectée
- **Diagnostic** :
  - Résistances rien d'anormal au début ; 0,07 A (ventilateur seulement)
  - PEX ~7 ohms, 1,8 ~1k, 5 V ~10k, mémoire ~50, cœur en court-circuit franc
  - 5 V et 1,8 présents, cœur 0, six bips
  - Vue en angle au microscope du contrôleur multiphase au dos révèle une diode manquante (3,3 sur un pad)
- **Outils** : multimètre, microscope (vue en angle), air chaud
- **Mesures clés** : 0,07 A; Cœur en court-circuit franc; PEX ~7 ohms
- **Cause** : Diode manquante près du contrôleur multiphase
- **Réparation** : Diode remplacée depuis un donneur ; cœur, mémoire, PEX présents
- **Résultat** : réparée
- **Difficulté (estimation)** : 2/5
- **Risques / sécurité** : non précisé
- **Astuces** : Regarder les composants sous un angle pour voir une pièce manquante

### NWR-033 : MSI RTX 4090

- **Vidéo** : [Nvidia RTX 4090 killed by energy drink](https://www.youtube.com/watch?v=QoWOYNPwqwE) (publiée le 23/03/2026, 459 s, 25754 vues)
- **Famille** : RTX 40 (Ada)
- **Symptôme** : Tuée par une boisson énergisante (liquide renversé)
- **Diagnostic** :
  - Courts-circuits sur 12 V et 5 V principal
  - Caméra thermique -> driver MOSFET mémoire en court-circuit
  - 5 V toujours en court -> caméra au dos : composants abîmés, trou brûlé -> creusé
  - 12 V toujours en court -> autre MOSFET remplacé ; point chaud = condensateur retiré
  - Doigts PCIe rongés par la corrosion
  - 12 V encore 6 ohms -> via en court-circuit
  - Pas d'alimentation, pas de 5 V : le buck 5 V n'a pas de 12 V en entrée ; bobine (depuis le slot) grillée servant de fusible
- **Outils** : caméra thermique, multimètre, microscope, air chaud
- **Mesures clés** : 12 V à 6 ohms (encore en court)
- **Cause** : Liquide : corrosion et courts-circuits multiples (MOSFET, condensateur, via, bobine)
- **Réparation** : Remplacement des MOSFET, condensateur, composants abîmés ; cratère rebouché ; doigts PCIe restaurés et redorés ; via réparé ; bobine et autre driver MOSFET remplacés
- **Résultat** : réparée
- **Difficulté (estimation)** : 5/5
- **Risques / sécurité** : Corrosion : dégâts cachés dans les couches internes
- **Astuces** : Après chaque réparation, revérifier les courts-circuits : il peut y en avoir plusieurs

### NWR-034 : Gigabyte RTX 5090

- **Vidéo** : [You wont believe how easy it was to fix this broken Gigabyte 5090](https://www.youtube.com/watch?v=-2x0fYSSmbc) (publiée le 07/04/2026, 584 s, 38000 vues)
- **Famille** : RTX 50 (Blackwell)
- **Symptôme** : Dommage physique (chute ?) ; refroidisseur cassé, backplate tordue, RMA refusée
- **Diagnostic** :
  - Mémoire en court-circuit franc (<1 ohm, devrait être 4-5)
  - PEX 27-31
  - Sous tension 2 A, caméra thermique : puce mémoire qui brille
- **Outils** : multimètre, caméra thermique, kérosène, air chaud
- **Mesures clés** : Mémoire <1 ohm (normal 4-5); PEX 27-31; 2 A
- **Cause** : Puce mémoire en court-circuit
- **Réparation** : Mastic nettoyé au kérosène ; puce mémoire qui brillait remplacée ; une autre puce cassée en deux ; poste
- **Résultat** : réparée
- **Difficulté (estimation)** : 3/5
- **Risques / sécurité** : Kérosène inflammable
- **Astuces** : non précisé

### NWR-035 : Gigabyte RTX 5090

- **Vidéo** : [Gigabyte 5090 NO SIGN OF LIFE repair](https://www.youtube.com/watch?v=cHOFRilFcSM) (publiée le 02/06/2026, 536 s, 39399 vues)
- **Famille** : RTX 50 (Blackwell)
- **Symptôme** : Aucun signe de vie (atelier précédent)
- **Diagnostic** :
  - Résistances mémoire/1,8/PEX OK, MSVDD/NVVDD ~0,5/0,15 ohm pas de court
  - Aucun courant ; 12 V entre mais ne sort pas
  - Fusible d'apparence OK mais intermittent : toucher/ponter le fusible -> alimentation
- **Outils** : multimètre, test mémoire, station de reballing
- **Mesures clés** : MSVDD/NVVDD ~0,5/0,15 ohm
- **Cause** : Fusible fissuré à l'intérieur (flexion/choc) ; puis puce mémoire A1
- **Réparation** : Fusible remplacé ; erreur mémoire A1 -> puce A1 rebillée
- **Résultat** : réparée
- **Difficulté (estimation)** : 3/5
- **Risques / sécurité** : non précisé
- **Astuces** : Un fusible peut être fissuré sans paraître grillé : le ponter pour tester

### NWR-036 : MSI RTX 4090 Gaming Trio

- **Vidéo** : [MSI RTX 4090 repair (crashing)](https://www.youtube.com/watch?v=Sv6uuTFfm6I) (publiée le 22/04/2026, 655 s, 24618 vues)
- **Famille** : RTX 40 (Ada)
- **Symptôme** : Plante dans certaines conditions (~45 % TDP) ; sur le banc ne poste pas
- **Diagnostic** :
  - 2,2 A
  - Test mémoire passe la première fois, erreur A1 au deuxième passage
  - Vis manquantes
- **Outils** : test mémoire, station de reballing
- **Mesures clés** : 2,2 A
- **Cause** : Problème mémoire A1 (puce de coin)
- **Réparation** : Reball (cœur, déduit de A1 en coin)
- **Résultat** : résultat non indiqué
- **Difficulté (estimation)** : 4/5
- **Risques / sécurité** : non précisé
- **Astuces** : Relancer le test mémoire plusieurs fois : une erreur peut n'apparaître qu'au second passage

### NWR-037 : Gigabyte RTX 4060 (sans backplate)

- **Vidéo** : [Repairing "WORKING" Gigabyte 4060](https://www.youtube.com/watch?v=L6w8SIss8H0) (publiée le 20/04/2026, 642 s, 33634 vues)
- **Famille** : RTX 40 (Ada)
- **Symptôme** : Signalée sans image / ne poste pas
- **Diagnostic** :
  - Inspecter le dos pour composants arrachés (pas de backplate) ; résistance rayée
  - Pas de court-circuit (12 V, 3,3, mémoire, fusibles, 5 V)
  - 0,7 A
  - Poste et fonctionne sous FurMark ; TDP 0 car pas de monitoring d'alimentation
  - Pads manquants sur la mémoire ; corrosion sous les billes d'une puce mémoire
- **Outils** : microscope, multimètre, FurMark
- **Mesures clés** : 0,7 A
- **Cause** : Aucune panne électrique ; pads manquants et corrosion sous une puce mémoire
- **Réparation** : Pads remplacés ; puce mémoire rebillée par précaution
- **Résultat** : aucune panne trouvée
- **Difficulté (estimation)** : 2/5
- **Risques / sécurité** : Corrosion sous les billes
- **Astuces** : Sans backplate, inspecter le dos de la carte

### NWR-038 : AMD RX 7900 XTX

- **Vidéo** : [How your motherboard can damage 7900xtx graphics card](https://www.youtube.com/watch?v=a_0s5TYqsgk) (publiée le 06/06/2026, 750 s, 55336 vues)
- **Famille** : AMD RX 7000 (RDNA3)
- **Symptôme** : Non détectée
- **Diagnostic** :
  - Le dissipateur du slot NVMe de la carte mère, juste au-dessus du slot PCIe x16, se coince sous le capot arrière et pousse un transistor (U-gate) au dos
- **Outils** : microscope, fer, fil de pontage, résine UV
- **Mesures clés** : non précisé
- **Cause** : U-gate au dos arraché par le dissipateur NVMe de la carte mère
- **Réparation** : U-gate remplacé, pad arraché ponté par un fil ; condensateur entaillé reflué ; rampe de résine UV devant le transistor pour dévier le dissipateur
- **Résultat** : réparée
- **Difficulté (estimation)** : 3/5
- **Risques / sécurité** : Insertion dans la carte mère peut arracher des composants au dos
- **Astuces** : Même panne vue deux fois sur la carte d'un autre client

### NWR-039 : ASRock RX 7900 XTX

- **Vidéo** : [Rare find. Asrock 7900 xtx hidden defect from factory](https://www.youtube.com/watch?v=xtOweXVaHQc) (publiée le 30/05/2026, 740 s, 31053 vues)
- **Famille** : AMD RX 7000 (RDNA3)
- **Symptôme** : Défaut d'usine caché (symptôme non clairement indiqué)
- **Diagnostic** :
  - Driver MOSFET (MPS MP87997) partiellement soulevé
  - Dessous : résistance/condensateur debout, non soudé d'usine
- **Outils** : microscope, oscilloscope, air chaud
- **Mesures clés** : 1,2 A; GFX absent (normal avant démarrage)
- **Cause** : Composant non soudé d'usine sous le driver MOSFET
- **Réparation** : Driver MOSFET remplacé ; driver MOSFET fonctionne à l'oscilloscope ; image, charge légère sans artefacts
- **Résultat** : réparée
- **Difficulté (estimation)** : 3/5
- **Risques / sécurité** : non précisé
- **Astuces** : non précisé

### NWR-040 : XFX RX 7900 XTX

- **Vidéo** : [Another AMD 7900xtx died. Why you should stick to Nvidia ?](https://www.youtube.com/watch?v=1alAiTouG_Y) (publiée le 03/06/2026, 684 s, 40339 vues), cas n°1 de la vidéo
- **Famille** : AMD RX 7000 (RDNA3)
- **Symptôme** : Seulement 0,8 A
- **Diagnostic** :
  - Problème 12 V 360 ohms
  - Courts-circuits francs sur les rails 0,75, 1,8, 1,3 (reliés au cœur)
  - Injection 1 V (0,5 A) + caméra thermique : coin du cœur qui s'allume
  - Court 1,8 au buck converter, court 1,3 à l'intérieur du cœur
- **Outils** : multimètre, injection de tension, caméra thermique
- **Mesures clés** : 0,8 A; Courts-circuits 0,75 / 1,8 / 1,3 V
- **Cause** : Cœur mort
- **Réparation** : Aucune (irréparable)
- **Résultat** : non réparable
- **Difficulté (estimation)** : 5/5
- **Risques / sécurité** : non précisé
- **Astuces** : non précisé

### NWR-041 : ASRock RX 7900 XTX

- **Vidéo** : [Another AMD 7900xtx died. Why you should stick to Nvidia ?](https://www.youtube.com/watch?v=1alAiTouG_Y) (publiée le 03/06/2026, 684 s, 40339 vues), cas n°2 de la vidéo
- **Famille** : AMD RX 7000 (RDNA3)
- **Symptôme** : Pas d'alimentation/rien à l'écran ; détectée, pas d'image
- **Diagnostic** :
  - Test mémoire : erreurs F0 (près du crochet PCIe, zone de flexion)
  - Puce déjà remplacée par le RMA (sans plomb)
  - Puce retirée, pas de pads arrachés
- **Outils** : test mémoire, station de reballing, soudure au plomb
- **Mesures clés** : non précisé
- **Cause** : Puce mémoire F0 défaillante (zone de flexion)
- **Réparation** : Reball avec soudure au plomb, reflow des puces voisines
- **Résultat** : réparée
- **Difficulté (estimation)** : 4/5
- **Risques / sécurité** : Flexion/sag de la carte
- **Astuces** : Soutenir la carte contre l'affaissement ; ne pas overclocker AMD

### NWR-042 : Asus ROG Strix RTX 3090

- **Vidéo** : [Common problem with Asus STRIX 3090 (screw of death)](https://www.youtube.com/watch?v=lzKnpMOzWAY) (publiée le 26/04/2026, 884 s, 39618 vues)
- **Famille** : RTX 30 (Ampere)
- **Symptôme** : « Screw of death » : vis trop longue enfoncée dans les couches du PCB après changement de pads
- **Diagnostic** :
  - Court-circuit 12 V, driver MOSFET gonflé/brûlé
  - Remplacé, pistes réparées ; toujours en court
  - Caméra thermique signature faible (~3 A) -> deuxième driver MOSFET (bille de soudure de claquage sur le côté)
  - Sous tension avec caméra -> d'autres driver MOSFET semblent défaillants
  - Contrôleur remplacé (monté tourné de 90° une fois)
  - Broche PWM en court-circuit ; résistance soulevée pour isoler contrôleur ou MOSFET -> court côté MOSFET
- **Outils** : multimètre, caméra thermique, air chaud, microscope
- **Mesures clés** : Court-circuit 12 V; ~3 A en injection
- **Cause** : Vis trop longue ayant percé le PCB : 3 driver MOSFET et le contrôleur de phases détruits
- **Réparation** : Remplacement des driver MOSFET et du contrôleur de phases ; cœur survécu
- **Résultat** : réparée
- **Difficulté (estimation)** : 4/5
- **Risques / sécurité** : Vis trop longues ; pas de fusibles 12 V sur Asus
- **Astuces** : Soulever une résistance pour savoir si le court vient du contrôleur ou du MOSFET

### NWR-043 : Gigabyte (modèle non précisé ; RMA refusée pour dommage de coin)

- **Vidéo** : [Another graphics card failed due to missing temperature data](https://www.youtube.com/watch?v=eXlVnZHgVgU) (publiée le 16/04/2026, 813 s, 25282 vues)
- **Famille** : non précisé
- **Symptôme** : Poste mais sous FurMark ventilateurs à fond, extinction à pleine charge
- **Diagnostic** :
  - Carte très voilée/tordue (affaissement, non soutenue)
  - Pâte à moitié sèche sur le cœur
  - Pas de température hotspot rapportée -> surchauffe du hotspot invisible alors que le cœur semble OK
- **Outils** : FurMark, règle/planéité, pâte thermique
- **Mesures clés** : FurMark 1080p ~100 % TDP, ventilateurs ~32 %
- **Cause** : Carte voilée et pâte sèche ; surchauffe du hotspot
- **Réparation** : Carte remise à plat, pâte remplacée ; plus de plantage
- **Résultat** : réparée
- **Difficulté (estimation)** : 2/5
- **Risques / sécurité** : Surchauffe
- **Astuces** : Surveiller la température hotspot, pas seulement celle du cœur

### NWR-044 : MSI RTX 5090 SUPRIM

- **Vidéo** : [MSI 5090 SUPRIM repair. does MSI make good 5090 ?](https://www.youtube.com/watch?v=uAxUqMkU9fk) (publiée le 17/06/2026, 836 s, 48295 vues)
- **Famille** : RTX 50 (Blackwell)
- **Symptôme** : Ventilateurs tournent mais seulement ~1 A
- **Diagnostic** :
  - Résistances : mémoire 4 ohms, 1,2, PEX, 12, 5, 3,3 OK
  - 5 V, 1,8, 1,2 présents ; PEX, mémoire, MSVDD, NVVDD absents
  - Inspection : résistance à moitié cassée près du DisplayPort au dos (pads cassés), lit encore 1k
- **Outils** : multimètre, microscope, fer
- **Mesures clés** : ~1 A; Mémoire 4 ohms; Résistance lit 1k
- **Cause** : Résistance à moitié cassée au dos près du DisplayPort
- **Réparation** : Résistance remplacée ; cœur, MSVDD, mémoire, PEX reviennent
- **Résultat** : réparée
- **Difficulté (estimation)** : 2/5
- **Risques / sécurité** : non précisé
- **Astuces** : 5090 sans cœur/mémoire/PEX mais autres rails présents -> vérifier cette résistance; Pas de fusibles sur les MSI série 50

### NWR-045 : RTX 4090 (passée par un autre atelier)

- **Vidéo** : [What you get by sending RTX 4090 to the wrong place or repair](https://www.youtube.com/watch?v=F0rjLXrDq68) (publiée le 20/05/2026, 773 s, 66485 vues), cas n°1 de la vidéo
- **Famille** : RTX 40 (Ada)
- **Symptôme** : Plante à l'initialisation des pilotes ; cœur à 100 °C même pendant le test mémoire
- **Diagnostic** :
  - Pads épais empilés, pads manquants (pads déplacés du dos vers l'avant) -> flexion de la carte
- **Outils** : pads thermiques, pâte thermique
- **Mesures clés** : Cœur 100 °C
- **Cause** : Pads mal remontés par un autre atelier
- **Réparation** : Pads (2 mm mémoire) et pâte (GD2) remplacés
- **Résultat** : résultat non indiqué
- **Difficulté (estimation)** : 2/5
- **Risques / sécurité** : Surchauffe 100 °C
- **Astuces** : non précisé

### NWR-046 : MSI RTX 4080

- **Vidéo** : [What you get by sending RTX 4090 to the wrong place or repair](https://www.youtube.com/watch?v=F0rjLXrDq68) (publiée le 20/05/2026, 773 s, 66485 vues), cas n°2 de la vidéo
- **Famille** : RTX 40 (Ada)
- **Symptôme** : Alimentation du PC a explosé, la carte ne marchait plus
- **Diagnostic** :
  - 12 V pas en court-circuit ; limite de courant ; ~1,5 A
  - Poste, fonctionne, fréquences/TDP/lignes de données bons
- **Outils** : multimètre, testeur de lignes de données
- **Mesures clés** : ~1,5 A
- **Cause** : Aucune panne trouvée
- **Réparation** : Aucune
- **Résultat** : aucune panne trouvée
- **Difficulté (estimation)** : 1/5
- **Risques / sécurité** : non précisé
- **Astuces** : non précisé

### NWR-047 : RTX 4090 Founders Edition (première révision)

- **Vidéo** : [Early 4090 Founders edition have this weird problem](https://www.youtube.com/watch?v=KvsvqIGQaVA) (publiée le 19/04/2026, 1003 s, 48431 vues)
- **Famille** : RTX 40 (Ada)
- **Symptôme** : Ne poste pas, non détectée
- **Diagnostic** :
  - Pas de court-circuit (mémoire, PEX, 5, 12, 3,3 OK)
  - Broches du connecteur 12VHPWR pliées/enfoncées
  - ~1,5 A (bas) ; 1,2, 1,8, 5, mémoire, cœur présents ; six bips
  - Caméra thermique : tous les étages fonctionnent ; PEX présent
  - Test mémoire : PCI device not found
  - Sortie du U-gate de détection PCIe OK ; testeur de lignes toutes LED ; signal de l'oscillateur flou
  - Reball du cœur : rien ; connecteur remplacé : rien
  - Continuité oscillateur-cœur vérifiée en soulevant une résistance/coupant une piste -> connecté
  - Caméra thermique : petite puce près du buck mémoire à 84 °C (seulement sur cette révision)
- **Outils** : multimètre, caméra thermique, test mémoire, testeur de lignes de données, station de reballing
- **Mesures clés** : ~1,5 A; Petite puce à 84 °C; Après remplacement résistances de broches en kohms, 1,8 A
- **Cause** : Petite puce près du buck converter mémoire défectueuse
- **Réparation** : Puce remplacée depuis un donneur Gigabyte ; signal oscillateur bon
- **Résultat** : réparée
- **Difficulté (estimation)** : 4/5
- **Risques / sécurité** : Broches de connecteur pliées
- **Astuces** : Une puce anormalement chaude à la caméra thermique peut être la coupable

### NWR-048 : EVGA RTX 3090

- **Vidéo** : [Almost every EVGA graphics card has this problem Part 2](https://www.youtube.com/watch?v=tklaBHjFcyw) (publiée le 15/10/2026, 1129 s, 67490 vues)
- **Famille** : RTX 30 (Ampere)
- **Symptôme** : Voyant rouge
- **Diagnostic** :
  - Fusible lit ~440k (grillé) contre une montée normale vers ~20k
  - Mémoire, 1,8, PEX OK
  - Fusible grillé, court-circuit après le fusible
  - Injection + caméra thermique -> driver MOSFET mort (AL00)
  - Court disparu mais résistance 12 V encore basse (~350-640 ohms contre plusieurs kohms)
  - Caméra thermique : puce de monitoring (PMIC) à l'avant qui chauffe ~30-39 °C ; lectures de broches en mode diode
- **Outils** : multimètre (mode diode), injection de tension, caméra thermique, air chaud
- **Mesures clés** : Fusible ~440k; 12 V ~350-640 ohms; PMIC ~30-39 °C
- **Cause** : Driver MOSFET mort + fusible grillé ; PMIC dégradé
- **Réparation** : Driver MOSFET et fusible remplacés ; PMIC remplacé par précaution -> ne chauffe plus, résistance 12 V normalisée
- **Résultat** : réparée
- **Difficulté (estimation)** : 3/5
- **Risques / sécurité** : Puces fausses/d'occasion venues de Chine
- **Astuces** : Presque toujours, quand un fusible grille, le PMIC est abîmé; Pré-étamer les puces neuves

### NWR-049 : RTX 4090

- **Vidéo** : [Can BAKING your graphics card fix it ?](https://www.youtube.com/watch?v=PapmaDM8AII) (publiée le 15/06/2026, 1317 s, 55132 vues)
- **Famille** : RTX 40 (Ada)
- **Symptôme** : Superposition ne se lance pas, test mémoire plante après ~3 itérations, FurMark gèle après quelques secondes, Windows ~5 FPS ; pas de surchauffe
- **Diagnostic** :
  - Cœur déjà rebillé (a marché temporairement), mémoire refluée
  - Expérience : cœur retiré, cuit sur une plaque pour recoller la puce au substrat, rebillé, ressoudé
- **Outils** : benchmarks (Superposition, FurMark, Steel Nomad), station de reballing, plaque chauffante
- **Mesures clés** : non précisé
- **Cause** : Cœur mort (zone spécifique sollicitée par Steel Nomad)
- **Réparation** : Aucune : cuisson sans effet
- **Résultat** : non réparable
- **Difficulté (estimation)** : 5/5
- **Risques / sécurité** : Cuisson/reflow : n'arrange pas les cœurs modernes
- **Astuces** : Un reball qui marche puis retombe indique souvent un cœur mort

### NWR-050 : Zotac RTX 3080 Ti

- **Vidéo** : [Zotac 3080Ti](https://www.youtube.com/watch?v=t0Nq_AwsiDc) (publiée le 20/03/2026, 1293 s, 38553 vues)
- **Famille** : RTX 30 (Ampere)
- **Symptôme** : Quelque chose a brûlé/fumé
- **Diagnostic** :
  - Pas de court-circuit (1,8, mémoire, PEX, 12 V, 3,3, 5 V)
  - Les deux connecteurs d'alimentation PCIe 8 broches fondus (câbles probablement mal enfoncés)
  - 1,78 A ; PEX, mémoire, cœur, MSVDD, 1,8 présents ; poste
- **Outils** : multimètre, soudure basse température, tresse/pompe à dessouder
- **Mesures clés** : 1,78 A
- **Cause** : Connecteurs d'alimentation fondus (mauvais branchement probable)
- **Réparation** : Remplacement des deux connecteurs (crochets plastiques cassés en les serrant ; respecter l'orientation/encoche, donneur Zotac) ; pads 2 mm remplacés
- **Résultat** : réparée
- **Difficulté (estimation)** : 2/5
- **Risques / sécurité** : Connecteurs fondus : risque d'incendie ; Zotac série 30 sans fusibles 12 V sur les connecteurs
- **Astuces** : Règle des pads mémoire : mémoire au niveau ou sous le hotspot (hotspot-cœur 10-15 °C sur Nvidia); Backplate chaude après 5 min de FurMark = elle évacue bien la chaleur

### NWR-051 : EVGA RTX 3090

- **Vidéo** : [What happens when capacitors go bad on an EVGA 3090 ?](https://www.youtube.com/watch?v=EzqlYgpisPk) (publiée le 07/05/2026, 1310 s, 25773 vues)
- **Famille** : RTX 30 (Ampere)
- **Symptôme** : Tous les rails 12 V en court-circuit sauf celui du slot PCIe ; tous les fusibles grillés
- **Diagnostic** :
  - Injection + caméra thermique, courant augmenté -> condensateurs en court-circuit qui brillent (plusieurs)
  - Condensateurs retirés un par un jusqu'à disparition des courts
  - Fusibles remplacés ; un autre condensateur en court retiré ; ~2,5 A ; poste
  - GPU-Z : capteurs d'alimentation incohérents (~400 W par broche, 200 % TDP) -> problème de gestion d'alimentation
  - Comparaison des tensions de broches des PMIC avant/arrière : une broche à 11,2 V contre 11,8-11,9
- **Outils** : injection de tension, caméra thermique, soudure basse température, pompe à dessouder Hakko, multimètre
- **Mesures clés** : ~2,5 A; PMIC : 11,2 V contre 11,8-11,9 V
- **Cause** : Plusieurs condensateurs 12 V en court-circuit ; PMIC défectueux
- **Réparation** : Condensateurs en court retirés ; tous les condensateurs électrolytiques 12 V remplacés (16 V, 270 µF) ; fusibles remplacés ; PMIC remplacé ; TDP normal
- **Résultat** : réparée
- **Difficulté (estimation)** : 4/5
- **Risques / sécurité** : Condensateurs vieillis
- **Astuces** : L'autre 3090 hybride du même client avait des artefacts = cœur mort

### NWR-052 : Sapphire RX 7900 XTX

- **Vidéo** : [AMD 7900xtx killed by motherboard ? AGAIN ?](https://www.youtube.com/watch?v=aKn7wkcGPhM) (publiée le 23/05/2026, 1041 s, 38607 vues)
- **Famille** : AMD RX 7000 (RDNA3)
- **Symptôme** : Non détectée ; cassée une deuxième fois de la même façon après une réparation précédente
- **Diagnostic** :
  - U-gate (transistor) au dos arraché lors de l'insertion dans la carte mère/le riser, quelque chose passe sous le capot arrière
- **Outils** : microscope, fer, fils de pontage, résine UV
- **Mesures clés** : non précisé
- **Cause** : U-gate au dos arraché
- **Réparation** : U-gate remplacé ; pads arrachés pontés par fils (brûler le vernis du fil) ; résine UV transparente pour que l'objet glisse dessus
- **Résultat** : réparée
- **Difficulté (estimation)** : 3/5
- **Risques / sécurité** : non précisé
- **Astuces** : Note : GDDR7 Samsung sur 5090 perd des pads VCC/masse plutôt que des pads de données

### NWR-053 : RTX 5090 Founders Edition

- **Vidéo** : [Here is why it takes forever to repair 5090 founders edition](https://www.youtube.com/watch?v=GJCYav0RzOA) (publiée le 01/12/2026, 2329 s, 82565 vues)
- **Famille** : RTX 50 (Blackwell)
- **Symptôme** : Pas d'alimentation, presque aucun courant ; métal liquide sur le cœur ; connecteur abîmé déjà remplacé sans effet
- **Diagnostic** :
  - Pas de court-circuit (mémoire OK, cœur ~0,1 ohm)
  - 5 V et 12 V présents, autres tensions absentes
  - Puce de séquence 3,3 V sans enable
  - Activation forcée des rails en injectant ~1,3 V sur les broches enable pour voir quels rails démarrent
  - Buck converter avec sortie mais sans power good
- **Outils** : multimètre, injection de tension sur enable, air chaud, fer petite panne
- **Mesures clés** : Cœur ~0,1 ohm; Injection ~1,3 V sur enable
- **Cause** : Buck converter défectueux (sortie présente mais pas de power good)
- **Réparation** : Buck converter remplacé ; 1,2, séquence 3,3, mémoire, cœur reviennent
- **Résultat** : réparée
- **Difficulté (estimation)** : 4/5
- **Risques / sécurité** : Métal liquide ; design très serré, broches faciles à court-circuiter
- **Astuces** : Forcer l'enable d'un rail pour tester s'il peut fonctionner

### NWR-054 : Nvidia RTX PRO 6000 Blackwell (format FE)

- **Vidéo** : [$10K RTX PRO 6000 Blackwell repair](https://www.youtube.com/watch?v=erwFSfK6Ibk) (publiée le 18/06/2026, 2121 s, 132284 vues)
- **Famille** : RTX PRO Blackwell (pro)
- **Symptôme** : Dommage physique au connecteur ; pas d'affichage
- **Diagnostic** :
  - Broche de l'adaptateur PCIe de travers, redressée
  - Détectée sous Linux/Windows mais disparaît du gestionnaire de périphériques après installation du pilote
  - Soupçon de dommage sous le cœur -> reball du cœur ; caméra thermique OK
  - Bobine arrachée trouvée au microscope
  - Toujours pas d'affichage -> connecteur de nappe d'affichage abîmé (traces d'usure du loquet)
- **Outils** : microscope, station de reballing, caméra thermique, testeur de lignes de données, test mémoire
- **Mesures clés** : non précisé
- **Cause** : Bobine arrachée et probablement dommage sous le cœur ; nappe/adaptateur d'affichage abîmé
- **Réparation** : Reball du cœur ; bobine remplacée depuis un donneur ; adaptateur d'affichage/refroidisseur du donneur monté ; test mémoire sans erreur
- **Résultat** : réparée
- **Difficulté (estimation)** : 5/5
- **Risques / sécurité** : Design FE peu réparable
- **Astuces** : FE 3090 : mémoire Micron sensible à la chaleur peut se mettre en court après un reball du cœur

### NWR-055 : Nvidia RTX PRO 6000 Blackwell

- **Vidéo** : [Another RTX 6000 PRO killed by waterblock](https://www.youtube.com/watch?v=PIt_02rTgx0) (publiée le 06/10/2026, 2604 s, 180649 vues)
- **Famille** : RTX PRO Blackwell (pro)
- **Symptôme** : Tuée par un waterblock ; pas d'alimentation
- **Diagnostic** :
  - Inspection visuelle bords/trous de fixation/bobines
  - Seul le 5 V (avec power good) ; buck 1,2 sans enable ; enable du buck 1,8 tiré à la masse
  - Adaptateur d'alimentation Nvidia ne tirant pas la broche sense à la masse -> adaptateur aftermarket -> s'allume (3-5 A)
  - Ne poste pas ; détectée ; MODS boot reported failure, erreur 43 can't read BIOS
  - Puce BIOS retirée/reflashée, sans changement ; reball du cœur
  - Ensuite plus d'alimentation : rail 1,8 V en court-circuit (apparu après reball)
  - Injection 1 V puis 1,8 V + caméra thermique -> condensateur suspecté, retiré, toujours en court ; reball d'une puce mémoire lève le court
  - MODS 'PEX device manager not initialized' (vu sur 5080 = BIOS ou reball) ; BIOS d'origine remis, sans changement
- **Outils** : multimètre, boardview, caméra thermique, injection de tension, programmateur BIOS, station de reballing, MODS
- **Mesures clés** : 3-5 A; Rail 1,8 V en court-circuit
- **Cause** : Adaptateur d'alimentation, puis problème sous le cœur/mémoire (waterblock) ; puce mémoire en court-circuit sur le 1,8 V
- **Réparation** : Adaptateur aftermarket ; reball cœur et mémoire ; reflow du cœur avec flux -> poste, GPU-Z x16, 98 Go ; ensuite surchauffe ~15-20 °C de plus -> chambre à vapeur suspectée ; câble d'affichage sale/oxydé causant absence d'image
- **Résultat** : réparée
- **Difficulté (estimation)** : 5/5
- **Risques / sécurité** : Waterblock : tension mécanique ; reball peut créer de nouveaux courts-circuits
- **Astuces** : Un adaptateur d'alimentation peut empêcher la mise sous tension; Si la carte poste en basse résolution mais pas au-delà : problème de connexion d'affichage

### NWR-056 : EVGA RTX 2080 Super

- **Vidéo** : [Another Graphics card not working after cleaning with an air duster](https://www.youtube.com/watch?v=uLMzGwvoOuc) (publiée le 16/07/2023, 530 s, 3897445 vues)
- **Famille** : RTX 20 (Turing)
- **Symptôme** : Morte après nettoyage à l'air comprimé
- **Diagnostic** :
  - Pas de court-circuit ; testeur de lignes de données (aussi pour repérer de mauvaises soudures sous le cœur)
  - Presque pas de courant ; une des trois bobines 12 V a un fusible grillé
  - ~2 A ; alimentation mémoire et cœur OK ; phases OK ; test mémoire réussi
  - Sous Windows cœur bloqué à 300 MHz, TDP > 200 %
  - Petite puce remplacée depuis un donneur 1070
  - <500 ohms sur le rail 12 V du slot (trop bas) ; injection 12 V dans le fusible -> puce de limitation de puissance qui brille
- **Outils** : multimètre, testeur de lignes de données, injection de tension, caméra thermique, EVGA Precision X
- **Mesures clés** : <500 ohms sur 12 V du slot; Plusieurs kohms après réparation
- **Cause** : Fusible grillé puis puce de limitation de puissance défectueuse ; réglage ventilateurs
- **Réparation** : Fusible remplacé ; puce de limitation remplacée ; reset des défauts Precision X -> -15 °C
- **Résultat** : réparée
- **Difficulté (estimation)** : 3/5
- **Risques / sécurité** : non précisé
- **Astuces** : Un logiciel de réglage peut brider les ventilateurs

### NWR-057 : PNY RTX 4080

- **Vidéo** : [PNY 4080 from paper weight to working 4080](https://www.youtube.com/watch?v=iY1X1_GXxaE) (publiée le 06/02/2026, 315 s, 18092 vues)
- **Famille** : RTX 40 (Ada)
- **Symptôme** : « Presse-papier » selon le client ; ne poste pas
- **Diagnostic** :
  - Résistances mesurées, microscope : rien d'arraché
  - ~1 A
  - Test mémoire : erreurs pointant une puce loin de la zone dangereuse -> soupçon sous le cœur
- **Outils** : multimètre, microscope, test mémoire, station de reballing
- **Mesures clés** : ~1 A
- **Cause** : Problème sous le cœur (soupçonné)
- **Réparation** : Reball du cœur et de cette puce mémoire ; quelques condensateurs morts à cause de la chaleur remplacés ; poste
- **Résultat** : réparée
- **Difficulté (estimation)** : 4/5
- **Risques / sécurité** : Chaleur du reball : condensateurs voisins
- **Astuces** : Une erreur mémoire sur une puce loin de la zone de danger peut venir du cœur

### NWR-058 : Asus TUF RTX 5090

- **Vidéo** : [5090 TUF repair](https://www.youtube.com/watch?v=vkb0buscnxc) (publiée le 30/01/2026, 560 s, 45782 vues)
- **Famille** : RTX 50 (Blackwell)
- **Symptôme** : Courant instable 3-4 A ; déjà modifiée/ouverte
- **Diagnostic** :
  - Cinq condensateurs arrachés d'un côté avec leurs pads
  - Pas de court-circuit (mémoire, PEX, 1,8, 12 V, 5 V)
  - Poste quand même ; note du client : condensateurs cassés
- **Outils** : multimètre, caméra thermique, préchauffeur, grattoir
- **Mesures clés** : Courant instable 3-4 A
- **Cause** : Condensateurs arrachés avec pads de masse
- **Réparation** : Condensateurs 270 µF 16 V remplacés depuis un donneur Asus ; pads de masse arrachés : gratté jusqu'à la couche de masse interne et soudé directement
- **Résultat** : partielle / résultat final non montré
- **Difficulté (estimation)** : 3/5
- **Risques / sécurité** : Condensateurs électrolytiques sensibles à la chaleur : préchauffer
- **Astuces** : Préchauffer réduit le choc thermique sur les composants

### NWR-059 : Gigabyte RTX 5090

- **Vidéo** : [Gigabyte 5090 just randomly quit](https://www.youtube.com/watch?v=iKhBmLbaoJQ) (publiée le 15/03/2026, 1165 s, 54117 vues)
- **Famille** : RTX 50 (Blackwell)
- **Symptôme** : A lâché d'un coup, morte ; avait un waterblock, sans pads, cœur sec
- **Diagnostic** :
  - Ventilateurs à 100 % = signe de cœur détaché de la carte
  - ~3-4 A ; pas de court-circuit (mémoire, 5, 12, PEX, 1,2, 1,8) ; six bips
  - Testeur de lignes OK
  - Caméra thermique : seule la moitié des puces mémoire chauffe ; comportement change à chaud
  - Reball du cœur ; milliohmmètre 0,23 / 0,458 ohm sous le cœur ; ventilateurs ne s'emballent plus ; toujours pas d'image
  - Puce BIOS lue : un seul mot ('configuration'), vide
- **Outils** : multimètre, milliohmmètre, testeur de lignes de données, caméra thermique, station de reballing, programmateur BIOS, ultrasons
- **Mesures clés** : ~3-4 A; ~2,3 A; 0,23 / 0,458 ohm
- **Cause** : Cœur détaché (reball nécessaire) et BIOS corrompu/vide ; switch BIOS suspecté
- **Réparation** : Reball du cœur ; BIOS reflashé ; poste
- **Résultat** : réparée
- **Difficulté (estimation)** : 4/5
- **Risques / sécurité** : Waterblock
- **Astuces** : Ventilateurs à 100 % peuvent indiquer un cœur détaché

### NWR-060 : MSI RTX 5090 (restauration)

- **Vidéo** : [MSI 5090 restoration could have been easier](https://www.youtube.com/watch?v=rjt0DYx9al4) (publiée le 25/12/2026, 1372 s, 33961 vues)
- **Famille** : RTX 50 (Blackwell)
- **Symptôme** : Carte reçue comme donneuse de Chine, cœur/mémoire retirés sans soin, condensateurs électrolytiques gonflés/surchauffés
- **Diagnostic** :
  - Condensateurs repeuplés, bobine ressoudée, cœur et puces mémoire transplantés
  - Courts-circuits : mémoire 2,3 ohms, PEX 1,85, cœur 0,4/0,1 ohm
  - S'allume ; ne poste pas ; détectée ; erreur mémoire A1
  - Résistance manquante près de A1, comparée aux voisines
- **Outils** : multimètre, test mémoire, microscope, air chaud
- **Mesures clés** : Mémoire 2,3 ohms; PEX 1,85; Cœur 0,4/0,1 ohm
- **Cause** : Résistance manquante près de la puce A1 (arrachée lors du démontage du donneur)
- **Réparation** : Résistance remplacée depuis un donneur ; poste
- **Résultat** : réparée
- **Difficulté (estimation)** : 4/5
- **Risques / sécurité** : non précisé
- **Astuces** : Carte sœur Zotac 5090 : canal mémoire E0 intermittent jusqu'au ressoudage de quelques résistances au dos

### NWR-061 : Gigabyte RTX 4090 Windforce V2

- **Vidéo** : [Will "Budget" 4090 from Gigabyte survive shipping damage ?](https://www.youtube.com/watch?v=k77kSkw9H2Q) (publiée le 22/02/2026, 1953 s, 46603 vues)
- **Famille** : RTX 40 (Ada)
- **Symptôme** : Dégât d'expédition ; RMA refusée (pad PCB perdu)
- **Diagnostic** :
  - Condensateurs arrachés côté PCIe, U-gate manquant (séquence 3,3 V), résistance manquante, pistes/pads arrachés
  - Comparaison avec boardview et carte intacte
  - Après reball du cœur : ne poste pas ; erreur d'entraînement mémoire A1
- **Outils** : microscope, boardview, pads de remplacement, masque UV, station de reballing, testeur de lignes de données
- **Mesures clés** : Cœur 0,3 ohm
- **Cause** : Dommage physique d'expédition + pads arrachés sous mémoire/cœur
- **Réparation** : U-gate et composants remplacés ; pads restaurés avec pads et queues de pads ; masque UV ; condensateurs 1 pF de lignes de données depuis un donneur Asus ; reball cœur puis puce mémoire A1 ; poste
- **Résultat** : réparée
- **Difficulté (estimation)** : 5/5
- **Risques / sécurité** : Carte vrillée
- **Astuces** : Ne jamais reflower un cœur qu'on n'a pas rebillé (vrillage de la carte); Les fusibles protègent les cartes

### NWR-062 : EVGA RTX 3090

- **Vidéo** : [Your EVGA 3090 will soon break  Now to fix it properly](https://www.youtube.com/watch?v=ecMrQzIn3b8) (publiée le 16/02/2026, 885 s, 31661 vues)
- **Famille** : RTX 30 (Ampere)
- **Symptôme** : Voyant rouge ; passée au moins 3 fois en RMA (autocollants empilés)
- **Diagnostic** :
  - Continuité : un rail 12 V sans bip = fusible grillé (les autres bipent avec courbe montante pendant la charge des condensateurs)
  - Microscope : driver MOSFET avec billes de soudure sur le côté
  - Injection après le fusible + caméra thermique -> driver MOSFET défectueux (voisin de celui suspecté)
  - Marquages non d'origine sur certains MOSFET
- **Outils** : multimètre (continuité), microscope, injection de tension, caméra thermique, oscilloscope
- **Mesures clés** : Limite 4 A
- **Cause** : Driver MOSFET défectueux et fusible grillé
- **Réparation** : Fusible et deux driver MOSFET remplacés ; courts disparus ; phases régulières à l'oscilloscope ; poste ; Heaven fréquence max, relevés de puissance à peu près corrects
- **Résultat** : partielle / résultat final non montré
- **Difficulté (estimation)** : 3/5
- **Risques / sécurité** : non précisé
- **Astuces** : Sur EVGA, des driver MOSFET liés : un défectueux peut tuer son voisin; 90-99 % des cas de driver MOSFET grillé ont aussi des problèmes de gestion d'alimentation

### NWR-063 : RTX 4090

- **Vidéo** : [The 4090 that didnt let me sleep](https://www.youtube.com/watch?v=FqImiDAprJk) (publiée le 25/02/2026, 1781 s, 58854 vues)
- **Famille** : RTX 40 (Ada)
- **Symptôme** : Dommage physique : doigts PCIe abîmés/délaminés, PCB fissuré
- **Diagnostic** :
  - Doigt délaminé recollé à la cyanoacrylate + air chaud ; pad de doigt manquant remplacé par un pad prélevé sur un donneur (Asus)
  - Via fissuré -> goutte de soudure
  - Pas d'alimentation : 12 V du PCIe n'arrive pas, fusible fissuré en deux (pas de court)
  - Ne poste pas ; test mémoire A1
  - Plus tard bloquée à 210 MHz = signe de carte fissurée
  - Creusé les couches de la fissure, pistes coupées réparées
  - Toujours fréquence basse, relevés de puissance faux (150 W annoncés sur le slot)
  - Connexion de mesure du shunt coupée par la fissure : 44 ohms au lieu de ~0
- **Outils** : microscope, colle cyanoacrylate, lame de rasoir, ruban Kapton, multimètre, test mémoire, station de reballing, testeur de lignes de données, fil de pontage
- **Mesures clés** : 1,2 A; 44 ohms au lieu de ~0
- **Cause** : Dommages physiques : doigts, fusible fissuré, puce mémoire A1, pistes coupées par la fissure dont la mesure du shunt
- **Réparation** : Doigts réparés ; fusible remplacé ; puce A1 rebillée, pads réparés ; pistes réparées ; fil de pontage sur la mesure du shunt
- **Résultat** : réparée
- **Difficulté (estimation)** : 5/5
- **Risques / sécurité** : La chaleur décolle la cyanoacrylate
- **Astuces** : Bloquée à 210 MHz : chercher une fissure/piste coupée liée au monitoring d'alimentation

### NWR-064 : PowerColor RX 7900 XTX

- **Vidéo** : [AMD chiplet GPU 7900 XTX starting to fail](https://www.youtube.com/watch?v=HSTWmQMkZEw) (publiée le 28/02/2026, 1943 s, 69781 vues)
- **Famille** : AMD RX 7000 (RDNA3)
- **Symptôme** : Plante ; ne poste pas
- **Diagnostic** :
  - Détectée ; test mémoire passe mais lentement (signal d'alerte)
  - Reball des puces mémoire (sous compound, peuvent donner un faux succès) et du cœur
  - Mémoire 12 ohms, Samsung VCI 9 ohms, pas de court
  - Toujours pas de post ; erreur 43 sous Windows ; pas de pads abîmés
- **Outils** : test mémoire, station de reballing, multimètre
- **Mesures clés** : Mémoire 12 ohms; VCI 9 ohms
- **Cause** : Cœur mort (chiplets)
- **Réparation** : Aucune (abandon)
- **Résultat** : non réparable
- **Difficulté (estimation)** : 5/5
- **Risques / sécurité** : non précisé
- **Astuces** : Reballer un cœur 7900 XTX avec des billes de 0,5 mm et cogner la puce peut court-circuiter le 3,3 V; Test mémoire lent mais réussi : BIOS, reball cœur ou reball de toutes les mémoires

### NWR-065 : ASRock RX 7900 XTX Phantom Gaming

- **Vidéo** : [Why AMD 7900 XTX is dying ?](https://www.youtube.com/watch?v=mOgiWhhzQbA) (publiée le 19/09/2026, 3372 s, 242330 vues)
- **Famille** : AMD RX 7000 (RDNA3)
- **Symptôme** : Pas d'affichage ; déjà manipulée/refluée
- **Diagnostic** :
  - Pas de court-circuit ; ~1,7 A ; détectée ; test mémoire rapide sans canal en défaut ; pas d'image HDMI ni DP
  - Flux inondant sous le cœur (reflow précédent)
  - Puce BIOS retirée (non détectée en circuit), reflashée, sans changement
  - Tensions 0,75, mémoire, VDDCI, VPP, SOC, USR présentes, GFX absent
  - Windows dit fonctionne correctement mais GPU-Z 0 Mo sans capteurs = erreur 43
  - Reball du cœur ; puces mémoire du bas avec nombreux pads arrachés sur les puces (non détectées, pas d'erreurs) -> remplacées depuis un donneur
  - Toujours pas de post ; puce BIOS remplacée, sans changement ; toutes les mémoires retirées, pas de dommage
  - Cœur transplanté sur carte donneuse : même comportement
- **Outils** : multimètre, test mémoire, programmateur BIOS (T76), station de reballing, microscope
- **Mesures clés** : ~1,7 A
- **Cause** : Cœur mort (chiplets suspectés séparés) ; puces mémoire abîmées
- **Réparation** : Aucune (cœur mort confirmé par transplantation)
- **Résultat** : non réparable
- **Difficulté (estimation)** : 5/5
- **Risques / sécurité** : Cœurs AMD fragiles : une grosse panne de tresse peut arracher un pad
- **Astuces** : Puces mémoire avec pads arrachés peuvent ne donner aucune erreur car non détectées

### NWR-066 : EVGA (3090 probable, « cursed EVGA »)

- **Vidéo** : [The curse of owning EVGA graphics card](https://www.youtube.com/watch?v=MGFoto5VBk0) (publiée le 21/02/2026, 2095 s, 33919 vues)
- **Famille** : RTX 30 (Ampere)
- **Symptôme** : Voyant rouge, retour sous garantie
- **Diagnostic** :
  - Historique : perte d'alimentation, V-mon power good absent, puce de monitoring remplacée plusieurs fois, BIOS corrompu reflashé, reflow du cœur, séquence 3,3 V sortant 4,3 V (diode près du connecteur ventilateur externe), erreurs mémoire E1 rebillées ; plus tard LED, driver MOSFET, fusible grillés ; bloquée à 70 % TDP
  - Maintenant : ligne ouverte sur un rail 12 V = fusible grillé ; court sur ce rail
  - Injection + caméra thermique ~2,5 A -> driver MOSFET qui chauffe
  - MOSFET voisin avec marquage différent (non d'origine) suspecté
  - Ensuite relevé de puissance bloqué à 1 W ; autre PC identique
- **Outils** : multimètre (mode diode), injection de tension, caméra thermique
- **Mesures clés** : ~2,5 A; 1 W relevé
- **Cause** : Driver MOSFET et fusible ; puce de monitoring avant défectueuse
- **Réparation** : Driver MOSFET et fusible remplacés ; puce de monitoring avant remplacée par celle du dos ; mise sous tension contrôlée avec caméra thermique ; rails 12 V identiques en mode diode ; relevés équilibrés ~12 W/9 W/12 W
- **Résultat** : réparée
- **Difficulté (estimation)** : 4/5
- **Risques / sécurité** : Puce soudée à l'envers = court-circuit à la mise sous tension
- **Astuces** : Comparer les rails 12 V en mode diode (courbes); EVGA partage le PWM entre phases

### NWR-067 : EVGA RTX 3090

- **Vidéo** : [This is why it takes so long to fix EVGA graphics cards](https://www.youtube.com/watch?v=ubwtPi07wak) (publiée le 15/11/2026, 2657 s, 48163 vues)
- **Famille** : RTX 30 (Ampere)
- **Symptôme** : Non détectée, voyant rouge sur le connecteur d'alimentation, pas d'alimentation ; déjà réparée (condensateurs électrolytiques 12 V en court-circuit)
- **Diagnostic** :
  - Pas de court-circuit (mémoire, 1,8, PEX) ; tente de démarrer une demi-seconde
  - 12 V et 5 V présents, 1,8 absent ; enable 1,8 absent mais pas tiré à la masse ; séquence 3,3 présente
  - Broche DRVON du contrôleur NCP81610 tirée à la masse (~50 ohms) sous tension
  - Diode de protection thermique retirée, sans changement
  - Injection 1,3-1,8 V sur broche du U-gate + caméra thermique, DRVON forcé, phases bizarres
  - Contrôleur arrière remplacé (neuf) ; s'allume et poste ; retombe en panne
  - Contrôleur remplacé à nouveau, U-gate remplacé, sans changement
  - Chaîne BS_OK / power good suivie jusqu'à un MOSFET d'enhancement ; ensuite MOSFET Q9 et Q7 remplacés
- **Outils** : multimètre, boardview, datasheet, injection de tension, caméra thermique, air chaud
- **Mesures clés** : DRVON ~50 ohms sous tension; DRVON plusieurs kohms (37K, 100K)
- **Cause** : Contrôleur tirant DRVON à la masse, puis MOSFET Q9/Q7 partiellement défaillants
- **Réparation** : Contrôleur, U-gate, Q9 et Q7 remplacés ; après Q7 démarrage instantané et constant
- **Résultat** : réparée
- **Difficulté (estimation)** : 5/5
- **Risques / sécurité** : non précisé
- **Astuces** : Suivre la chaîne d'activation (DRVON, U-gate, diode) avec le boardview

### NWR-068 : Nvidia H200 NVL

- **Vidéo** : [Nvidia H200 NVL repair (does not power on)](https://www.youtube.com/watch?v=YQbbBSp5jis) (publiée le 25/12/2025, 767 s, 65496 vues)
- **Famille** : Datacenter / mining (Hopper)
- **Symptôme** : Ne s'allume pas ; broches sense S3/S4 du connecteur 12 V haute puissance court-circuitées ensemble et pliées
- **Diagnostic** :
  - Broches du connecteur reconstruites avec des broches d'autres connecteurs, taillées, maintenues alignées avec du masque, fils soudés avec flux corrosif à basse température
  - Fils permutés ; toujours pas d'alimentation
  - Broches sense : 3,3 V sur certaines, une devrait être ~4,7k vers la masse ; brancher le câble faisait perdre le 3,3 V
- **Outils** : microscope, masque, flux corrosif, multimètre, caméra thermique
- **Mesures clés** : ~4,7k vers la masse; ~3 A après modification
- **Cause** : Broches sense du connecteur abîmées ; problème de détection du câble
- **Réparation** : Broches reconstruites ; une résistance retirée pour déconnecter la broche du power good et tromper la carte -> s'allume ; ses systèmes donnent erreur 12, renvoyée au client pour vérification
- **Résultat** : résultat non indiqué
- **Difficulté (estimation)** : 4/5
- **Risques / sécurité** : Flux corrosif
- **Astuces** : non précisé

### NWR-069 : AMD Radeon Pro W7800

- **Vidéo** : [Radeon W7800 Pro repair intermittent display loss](https://www.youtube.com/watch?v=xRsEug7vwcY) (publiée le 29/11/2025, 794 s, 25786 vues)
- **Famille** : AMD Radeon Pro (RDNA3)
- **Symptôme** : Perte d'affichage intermittente (note d'abord lue comme pas d'affichage)
- **Diagnostic** :
  - Pas de court-circuit ; lignes de données vérifiées ; ~1 A
  - Poste sur tous les DP ; écran noir jusqu'au chargement des pilotes (comportement AMD)
  - Surchauffe hotspot, écart cœur 15 °C+ -> nouveaux pads (0,75 mm) et pâte
  - Écran noir reproduit, système réactif ; mémoire Samsung sensible à l'affaissement
- **Outils** : multimètre, testeur de lignes de données, station de reballing
- **Mesures clés** : ~1 A; Écart hotspot 15 °C+
- **Cause** : Microfissure/pads sous les puces mémoire du bas (Samsung)
- **Réparation** : Reball des deux puces mémoire du bas ; poste même en pliant la carte
- **Résultat** : partielle / résultat final non montré
- **Difficulté (estimation)** : 4/5
- **Risques / sécurité** : Surchauffe
- **Astuces** : AMD peut afficher au boot puis écran noir jusqu'aux pilotes

### NWR-070 : RTX 5090 Founders Edition

- **Vidéo** : [Another victim of EKWB. This time its RTX 5090 FE](https://www.youtube.com/watch?v=QqEw7wYhEqU) (publiée le 23/01/2026, 858 s, 48929 vues)
- **Famille** : RTX 50 (Blackwell)
- **Symptôme** : Détruite par un waterblock EK : vis enfoncée dans la carte près de la zone des connecteurs d'affichage
- **Diagnostic** :
  - Trou dans le PCB, pistes coupées, pistes en court-circuit entre elles
  - Trou nettoyé ; courts-circuits vérifiés (mémoire ~4 ohms)
  - Pas d'alimentation ; caméra thermique : une puce chauffe
- **Outils** : microscope, multimètre, caméra thermique, fils de pontage
- **Mesures clés** : Mémoire ~4 ohms
- **Cause** : Vis du waterblock ayant percé le PCB et coupé des pistes
- **Réparation** : Fils de pontage pour les pistes coupées ; alimentation revient ; poste ; un DisplayPort perdu / image basse résolution
- **Résultat** : réparée
- **Difficulté (estimation)** : 4/5
- **Risques / sécurité** : Vis trop longues
- **Astuces** : Pas de boardview/schémas pour cette carte

### NWR-071 : MSI RTX 4080

- **Vidéo** : [MSI 4080 regular gamer what can go wrong ?](https://www.youtube.com/watch?v=YRG0CkS4p0k) (publiée le 12/12/2025, 797 s, 201479 vues)
- **Famille** : RTX 40 (Ada)
- **Symptôme** : Plante ; pas d'affichage sur aucun port ; détectée ; test mémoire passe ; fonctionne en secondaire ; tourne en x8
- **Diagnostic** :
  - Testeur de lignes : toutes OK ; broches nettoyées
  - Dans le slot ventilateurs 100 %, plus détectée ; sur riser fonctionne, FurMark OK
  - Affaissement simulé en tirant la carte -> ventilateurs à fond, système gelé
  - Soupçon de pads arrachés sous le cœur (straps coin bas gauche, contrôle ventilateurs coin bas droit)
  - Cœur soulevé ; ~9-10 pads arrachés sous le cœur
- **Outils** : testeur de lignes de données, riser, station de reballing, multimètre
- **Mesures clés** : 1,6 A
- **Cause** : Pads arrachés sous le cœur (affaissement/flexion)
- **Réparation** : Pads réparés, cœur rebillé ; poste
- **Résultat** : réparée
- **Difficulté (estimation)** : 4/5
- **Risques / sécurité** : Affaissement de la carte
- **Astuces** : Le testeur de lignes ne montre que la continuité, pas la qualité du signal

### NWR-072 : Asus ROG Astral RTX 5090

- **Vidéo** : [What liquid metal does to 5090 ?](https://www.youtube.com/watch?v=rM1hAbNIvw4) (publiée le 10/01/2026, 1202 s, 102706 vues)
- **Famille** : RTX 50 (Blackwell)
- **Symptôme** : A cessé de fonctionner après waterblock ; métal liquide partout sur la carte, sous les puces mémoire, autour du cœur
- **Diagnostic** :
  - Mémoire 4-5 ohms normal ; pas de court-circuit ; s'allume ; écran noir
  - Test mémoire (MODS) 'PCI device not found' alors que lspci détecte
  - Switch BIOS sans changement ; métal liquide nettoyé à l'alcool et aspiré
  - Puce BIOS retirée et seconde puce flashée, sans changement
  - Reball du cœur et de toutes les puces mémoire (métal liquide sous une puce)
- **Outils** : multimètre, MODS, programmateur BIOS, station de reballing, caméra thermique
- **Mesures clés** : Mémoire 4-5 ohms; Cœur MSVDD 0,575 / 0,175 ohm; 3-4 A
- **Cause** : Métal liquide (soupçonné) ; cause exacte non établie
- **Réparation** : Aucune : même erreur MODS après reball
- **Résultat** : non réparable
- **Difficulté (estimation)** : 5/5
- **Risques / sécurité** : Métal liquide conducteur
- **Astuces** : Retirer la puce BIOS pour la flasher (protection surintensité du programmateur refuse en circuit); MODS ne voit pas la carte mais lspci oui : mauvais signe selon lui

### NWR-073 : EVGA RTX 3080

- **Vidéo** : [Almost every EVGA graphics card has this problem](https://www.youtube.com/watch?v=o_6HaUzr0uI) (publiée le 22/12/2025, 1766 s, 111609 vues)
- **Famille** : RTX 30 (Ampere)
- **Symptôme** : L'alimentation du PC se coupe = court-circuit ; note client mentionnant une résistance de mesure
- **Diagnostic** :
  - Shunt lit 0 ; un fusible grillé ; 5 V, mémoire, PEX, 1,8, 3,3, 12 V slot OK
  - Injection 1 V puis plus puis 12 V dans le shunt + caméra thermique, rien au début
  - Tension maintenue : deux condensateurs 270 µF 16 V qui chauffent -> en court-circuit
  - Après réparation : GPU-Z ~8 V au lieu de 12 V sur les broches PCIe -> problème de monitoring typique EVGA 30 après court 12 V
  - PMIC arrière broches OK, remplacé quand même, sans changement
  - PMIC avant : broche 11,4 V contre 12,1 V de part et d'autre d'une résistance 100 ohms (résistance OK)
- **Outils** : multimètre, injection de tension, caméra thermique, soudure basse température, oscilloscope, GPU-Z
- **Mesures clés** : Shunt 0; PMIC 11,4 V vs 12,1 V; Après réparation : plusieurs kohms sur le 12 V du slot
- **Cause** : Deux condensateurs 12 V en court-circuit, fusible grillé ; PMIC avant défectueux
- **Réparation** : Condensateurs et fusible remplacés ; shunt ressoudé ; PMIC avant remplacé par la puce du dos ; tensions OK, TDP ~98 % ; fusible et shunt remplacés depuis un donneur 4090, TDP 100 % sous plus de charge
- **Résultat** : réparée
- **Difficulté (estimation)** : 4/5
- **Risques / sécurité** : non précisé
- **Astuces** : Mesurer entre le slot PCIe et la bobine vérifie shunt, fusible et bobine d'un coup; Un fusible peut devenir une résistance de quelques centaines d'ohms sans couper; Pointes de sonde bien aiguisées (papier de verre)

### NWR-074 : Nvidia Quadro RTX 8000 (48 Go)

- **Vidéo** : [Nvidia RTX 8000 Quadro no power repair](https://www.youtube.com/watch?v=DB1KkQsZe5Q) (publiée le 26/12/2025, 2143 s, 48536 vues)
- **Famille** : RTX pro (Turing)
- **Symptôme** : Pas d'alimentation
- **Diagnostic** :
  - Pas de court-circuit au départ ; très peu de courant
  - 5 V et 1,8 présents, cœur absent ; cœur ~0,12 ohm normal
  - Caméra thermique : puce qui brille, en court-circuit ; remplacée depuis un donneur EVGA, court disparu
  - Toujours pas d'alimentation, une autre puce chauffe
  - VCC 5 V manquant vers le contrôleur PWM du cœur suivi
  - 3,3 V auxiliaire manquant ; sortie 3,3 V aux en court-circuit
  - Injection 1 V + caméra thermique -> petite puce régulatrice 3,3 V chaude
- **Outils** : multimètre, caméra thermique, injection de tension, air chaud
- **Mesures clés** : Cœur ~0,12 ohm; Injection 1 V; ~2 A après réparation
- **Cause** : Puce en court-circuit puis régulateur 3,3 V auxiliaire en court-circuit
- **Réparation** : Les deux puces remplacées depuis des donneurs ; poste ; test mémoire réussi ; ensuite chambre à vapeur trouée, surchauffe -> refroidisseur HS, carte électriquement réparée
- **Résultat** : réparée
- **Difficulté (estimation)** : 4/5
- **Risques / sécurité** : Chambre à vapeur défaillante
- **Astuces** : non précisé

### NWR-075 : MSI RTX 3090 Ventus

- **Vidéo** : [What can happen if you take your GPU to a repair shop ?](https://www.youtube.com/watch?v=QV_12agqNOg) (publiée le 17/01/2026, 691 s, 83221 vues)
- **Famille** : RTX 30 (Ampere)
- **Symptôme** : A fumé dans un autre atelier de réparation
- **Diagnostic** :
  - Court-circuit 12 V ; bobine fissurée
  - Injection 1 V puis 1,8 V + caméra thermique
  - Tension fuyant vers le cœur via MSVDD (1,2 V vu) ; MSVDD 0,2 ohm pas en court-circuit
  - Microscope : billes de soudure sur le côté du deuxième driver MOSFET = grillé
- **Outils** : multimètre, injection de tension, caméra thermique, microscope, oscilloscope
- **Mesures clés** : MSVDD 0,2 ohm; ~2 A
- **Cause** : Driver MOSFET grillé et bobine fissurée
- **Réparation** : Driver MOSFET et bobine remplacés ; court disparu ; signal du driver MOSFET vérifié à l'oscilloscope ; image
- **Résultat** : réparée
- **Difficulté (estimation)** : 3/5
- **Risques / sécurité** : Fuite de tension vers le cœur
- **Astuces** : Un driver MOSFET remplacé peut être mort sans être en court-circuit : vérifier à l'oscilloscope

### NWR-076 : EVGA RTX 3090 (révision inhabituelle)

- **Vidéo** : [Rare and weird EVGA 3090 problem to have PART 1](https://www.youtube.com/watch?v=XWk_36VLGic) (publiée le 13/12/2025, 1181 s, 32614 vues)
- **Famille** : RTX 30 (Ampere)
- **Symptôme** : S'allumait puis mettait le 12 V en court-circuit, ressemblait à un driver MOSFET
- **Diagnostic** :
  - Petite puce unique (contrôleur ventilateur/LED du port ventilateur bleu) en court-circuit ; retirée, démarre et fonctionne
  - Ensuite tous les ventilateurs à 100 %
  - Pull-ups des entrées des U-gates déconnectés, toujours 1,8 V venant du cœur -> circuit PWM dans le cœur endommagé
  - Nouveau test plus tard : ventilateurs gauches corrects, droit à fond -> soupçon de soudure cassée sous le cœur
- **Outils** : multimètre, fer
- **Mesures clés** : non précisé
- **Cause** : Puce contrôleur ventilateur/LED en court-circuit ; puis contrôle PWM des ventilateurs défaillant
- **Réparation** : Puce retirée (ventilateur/LED perdus) ; partie 1, issue ouverte
- **Résultat** : partielle / résultat final non montré
- **Difficulté (estimation)** : 4/5
- **Risques / sécurité** : non précisé
- **Astuces** : non précisé

### NWR-077 : PowerColor RX 6800

- **Vidéo** : [Stay away from AMD 6800-6900 graphics cards](https://www.youtube.com/watch?v=TiSXPBqqTKg) (publiée le 22/11/2025, 492 s, 50648 vues)
- **Famille** : AMD RX 6000 (RDNA2)
- **Symptôme** : Ne poste pas, non détectée, ventilateurs à 100 %
- **Diagnostic** :
  - lspci : aucun périphérique ; testeur de lignes toutes OK
  - Carte affaissée/vrillée près du crochet ; mémoire Samsung
  - Sous tension : gros claquage/court-circuit à l'intérieur d'une partie du cœur
- **Outils** : testeur de lignes de données, règle, caméra
- **Mesures clés** : non précisé
- **Cause** : Cœur mort
- **Réparation** : Aucune
- **Résultat** : non réparable
- **Difficulté (estimation)** : 5/5
- **Risques / sécurité** : non précisé
- **Astuces** : Il n'accepte les 6800/6900 que si elles ne postent pas ; si elles postent mais plantent/artefactent, souvent cœur mort

### NWR-078 : Gigabyte RTX 4080

- **Vidéo** : [Gigabyte 4080 killed by design ?](https://www.youtube.com/watch?v=7mr_7WNEURk) (publiée le 19/11/2025, 244 s, 52666 vues)
- **Famille** : RTX 40 (Ada)
- **Symptôme** : RMA refusée (flèche autocollante) ; liquide entré par un trou de la backplate
- **Diagnostic** :
  - Pas de court-circuit sur les rails principaux
  - Seuls 12 V et 5 V présents, peu de courant
  - Corrosion autour de la puce de monitoring au dos
  - Puce retirée, broches OK, résistances autour corrodées
  - Valeurs identifiées depuis le boardview
- **Outils** : multimètre, microscope, boardview, air chaud, nettoyant contact
- **Mesures clés** : non précisé
- **Cause** : Corrosion due au liquide : résistances autour de la puce de monitoring
- **Réparation** : Résistances remplacées ; puce de monitoring ressoudée ; 1,8, 1,2, PEX, mémoire, cœur présents ; ne postait pas -> port HDMI nettoyé au nettoyant contact -> poste
- **Résultat** : réparée
- **Difficulté (estimation)** : 3/5
- **Risques / sécurité** : Corrosion
- **Astuces** : Un port HDMI sale peut empêcher l'affichage

### NWR-079 : MSI RTX 3070 Ti

- **Vidéo** : [MSI 3070Ti Cat assisted repair](https://www.youtube.com/watch?v=-faox7tpqy8) (publiée le 29/10/2025, 332 s, 20192 vues)
- **Famille** : RTX 30 (Ampere)
- **Symptôme** : Aspect neuf, sceau d'usine ; panne non précisée
- **Diagnostic** :
  - Pas de court 12 V ni mémoire ; fusibles OK ; PEX 12 ohms normal ; ligne de données, horloge, reset PEX OK
  - 1,8, 5 V, mémoire, PEX, cœur présents ; six bips ; ne poste pas
  - Test mémoire pointe une puce mémoire ; problème peut être sous le cœur
- **Outils** : multimètre, test mémoire, station de reballing
- **Mesures clés** : PEX 12 ohms
- **Cause** : Problème mémoire/sous le cœur (puce mémoire désignée par le test)
- **Réparation** : Reball du cœur (et de la puce, implicite) ; résistances et alimentation normales ; test mémoire réussi ; poste
- **Résultat** : réparée
- **Difficulté (estimation)** : 4/5
- **Risques / sécurité** : non précisé
- **Astuces** : Remplacer seulement la puce mémoire peut donner une réparation temporaire

### NWR-080 : Asus ROG Strix RTX 4090

- **Vidéo** : [Asus Strix 4090 0 power 0% TDP and the best way to apply thermal putty](https://www.youtube.com/watch?v=PJmwQ6q3Zh0) (publiée le 12/11/2025, 390 s, 25252 vues)
- **Famille** : RTX 40 (Ada)
- **Symptôme** : Affiche 0 V, 0 W et 0 % TDP mais fonctionne normalement ; sceau intact mais déjà ouverte (pâte sur les pads)
- **Diagnostic** :
  - Microscope : quelqu'un a enfoncé une vis dans la carte par le dessus (support anti-affaissement ?)
- **Outils** : microscope, fer, résine UV
- **Mesures clés** : 0 V / 0 W / 0 % TDP relevés
- **Cause** : Pistes abîmées par une vis
- **Réparation** : Pistes restaurées ; pas de court 12 V ni 3,3 V ; tous les paramètres réaffichés ; mastic appliqué avec résine UV autour des puces mémoire et du cœur
- **Résultat** : réparée
- **Difficulté (estimation)** : 3/5
- **Risques / sécurité** : Mastic thermique qui s'infiltre sous les puces
- **Astuces** : Résine UV autour des puces pour empêcher le mastic de passer dessous ; se retire à la chaleur

### NWR-081 : EVGA GTX 980 Classified Kingpin

- **Vidéo** : [RARE EVGA Kingpin resurection](https://www.youtube.com/watch?v=r6Vr1yclNhQ) (publiée le 20/11/2025, 1021 s, 26853 vues)
- **Famille** : GTX 900 (Maxwell)
- **Symptôme** : Erreurs mémoire sur D0 selon le propriétaire
- **Diagnostic** :
  - Difficulté à lancer le test mémoire série 900 (MODS/MATS/NVMT)
  - D0 est une puce de coin reliée au coin du GPU
  - Soudure cassée sous le cœur suspectée, mais la mémoire Samsung perd ses pads avant que le cœur ne fissure
  - Coin de la puce D0 ébréché
- **Outils** : test mémoire, air chaud
- **Mesures clés** : non précisé
- **Cause** : Puce mémoire D0 (Samsung) défectueuse/ébréchée
- **Réparation** : D0 remplacée par une puce fournie par le client ; MODS plus rapide, sans erreur
- **Résultat** : réparée
- **Difficulté (estimation)** : 3/5
- **Risques / sécurité** : non précisé
- **Astuces** : Samsung/Hynix : pads fragiles

### NWR-082 : Gigabyte Aorus RTX 4090

- **Vidéo** : [What happened to this 4090 ?](https://www.youtube.com/watch?v=NyQNwBMLKyg) (publiée le 30/10/2025, 1564 s, 92259 vues)
- **Famille** : RTX 40 (Ada)
- **Symptôme** : Client : connecteur fondu et composants arrachés ; refroidisseur très tordu, ailette de ventilateur cassée, une broche de connecteur enfoncée
- **Diagnostic** :
  - Courts-circuits francs sur 12 V, mémoire, probablement 1,8 ; 5 V et PEX OK
  - Injection 1 V sur 12 V + caméra thermique -> driver MOSFET SIC 653A légèrement lumineux
  - Driver MOSFET retiré, court 12 V disparu, mémoire toujours en court
  - 1,4 A, cœur qui chauffe ; tension mémoire appliquée -> bord du cœur qui brille
- **Outils** : multimètre, injection de tension, caméra thermique, air chaud
- **Mesures clés** : Courts-circuits 12 V et mémoire; 1,4 A
- **Cause** : Driver MOSFET en court-circuit puis cœur mort
- **Réparation** : Aucune (cœur mort)
- **Résultat** : non réparable
- **Difficulté (estimation)** : 5/5
- **Risques / sécurité** : Dommages physiques importants
- **Astuces** : non précisé

### NWR-083 : Gigabyte RTX 4070 Ti Super Windforce (10e de 10 cartes abîmées en transport)

- **Vidéo** : [10/10 graphics cards fixed](https://www.youtube.com/watch?v=9Tfts8yFW38) (publiée le 08/11/2025, 2233 s, 49530 vues)
- **Famille** : RTX 40 (Ada)
- **Symptôme** : Flèche RMA : condensateurs arrachés au dos ; légère torsion de la carte
- **Diagnostic** :
  - Deux condensateurs au dos remplacés depuis un donneur Gigabyte (ils empêchent la détection, à réparer d'abord)
  - Une piste réparée ; lignes de données OK
  - Test mémoire erreur A1
  - Cœur et puce mémoire A1 soulevés ; pads arrachés sous la puce mémoire
  - Pads suspects testés en poussant doucement avec un fer propre (un pad lâche s'est détaché)
- **Outils** : microscope, air chaud, masque UV, testeur de lignes de données, test mémoire, station de reballing, fer
- **Mesures clés** : 1,5 A
- **Cause** : Dommage d'expédition : condensateurs arrachés et pads arrachés sous la mémoire A1
- **Réparation** : Condensateurs remplacés ; pads réparés ; cœur et mémoire rebillés ; poste
- **Résultat** : réparée
- **Difficulté (estimation)** : 4/5
- **Risques / sécurité** : Grosse panne de fer pour la tresse peut arracher des pads
- **Astuces** : Un pad oxydé n'accepte pas la soudure tant qu'il n'est pas préparé et étamé; Le masque transparent ramollit à chaud : pas pour restaurer des pads BGA
