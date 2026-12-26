# Pannes fréquentes par famille de cartes (NorthWestRepair)

Basé uniquement sur les 83 cas de `cases.json`. Les numéros NWR-xxx renvoient à ces cas. C'est un échantillon, pas une statistique générale.

## RTX 50 (Blackwell) : 5090, 5070 Ti (16 cas)
- **Mémoire** : puce mémoire en court-circuit après chute (NWR-034), erreur A1 après fusible fissuré (NWR-035), erreurs D1/E/F2 avec mastic en excès (NWR-015), résistance manquante près de A1 (NWR-060), cœur détaché + BIOS vide (NWR-059).
- **Séquence d'alimentation** : puce de séquence 3,3 V défectueuse (NWR-024), buck converter sans power good (NWR-053), résistance à moitié cassée au dos près du DisplayPort → ni cœur, ni mémoire, ni PEX (NWR-044).
- **Driver MOSFET en court-circuit** après fumée, court sur 12 V et mémoire (NWR-001).
- **Dégâts physiques** : condensateurs arrachés avec leurs pads (NWR-058), vis de waterblock dans le PCB (NWR-070), pads arrachés sous la mémoire (NWR-026), pad arraché sous le cœur après overclocking (NWR-029), PCB fissuré (NWR-025).
- **Métal liquide / waterblock** : un cas non réparable (NWR-072).
- Remarques de Tony : pas de fusibles sur les MSI série 50 ; design FE très peu réparable.

## RTX 40 (Ada) : 4090, 4080, 4070 (21 cas)
- **Dégâts d'expédition / physiques** : composants arrachés côté PCIe, pads arrachés, reball cœur + mémoire (NWR-061, NWR-083), doigts PCIe et fissure, fusible fissuré, shunt coupé (NWR-063), bobine 5 V arrachée (NWR-009), refroidisseur tordu et cœur mort (NWR-082).
- **Liquide / corrosion** : boisson énergisante, courts multiples (NWR-033) ; liquide par un trou de backplate, résistances corrodées autour du monitoring (NWR-078) ; liquide, résistances 0 ohm (fusibles) grillées (NWR-003) ; silicone des pads sur le buck 1,8 V (NWR-014).
- **Condensateurs** : « capacitor plague » Asus, condensateurs en court-circuit + fusible PEX (NWR-005).
- **Mémoire** : puce C1 remplacée (NWR-018), erreur A1 (NWR-036), reball cœur + mémoire (NWR-057).
- **Affaissement (sag)** : pads arrachés sous le cœur, ventilateurs à 100 %, x8 (NWR-071).
- **Pannes rares** : petite puce près du buck mémoire sur 4090 FE première révision (NWR-047) ; vis dans la carte → 0 % TDP affiché (NWR-080) ; cœur mort malgré reball/cuisson (NWR-049).
- **Thermique** : pads mal remontés → 100 °C (NWR-045).

## RTX 30 (Ampere) : 3090, 3080, 3070 Ti (17 cas)
- **EVGA : driver MOSFET + fusible grillés, puis PMIC / monitoring d'alimentation abîmé** : motif récurrent (NWR-048, NWR-062, NWR-066, NWR-073, NWR-051). Tony dit que presque toujours, quand un fusible grille, le PMIC est abîmé, et que 90-99 % des driver MOSFET grillés entraînent des problèmes de gestion d'alimentation.
- **Condensateurs 12 V en court-circuit** sur EVGA 3090 (NWR-051, NWR-073).
- **Vis trop longue (« screw of death »)** sur Asus Strix 3090 : driver MOSFET et contrôleur de phases détruits (NWR-042).
- **Régulateurs** : PEX GS9216 mort après reflow (NWR-002) ; bobine et buck 5 V intermittents (NWR-030).
- **Résistances autour de la mémoire** : 6K au lieu de 360 ohms (NWR-013) ; reball cœur (NWR-079).
- **Fusible grillé + condensateur claqué** (NWR-016) ; puce grillée + MCU LED (NWR-017) ; driver MOSFET grillé + bobine fissurée (NWR-075) ; connecteurs 8 broches fondus (NWR-050).
- **Ligne de données PCIe** : condensateur → x16 qui tombe en Gen1 (NWR-011).
- **Contrôleur NCP81610 / MOSFET Q7-Q9** bloquant le démarrage (NWR-067) ; contrôleur ventilateur en court-circuit (NWR-076).

## RTX 20 (Turing) et GTX 900 (3 + 2 cas)
- RTX 20 : artefacts, puce mémoire morte + résistance pull-down (NWR-021) ; diode, puce de séquence 3,3 V et driver MOSFET (NWR-027) ; fusible + puce de limitation de puissance, cœur à 300 MHz (NWR-056).
- GTX 900 : driver MOSFET claqué après shunt mod (NWR-004) ; puce mémoire Samsung D0 (NWR-081).

## Cartes pro / datacenter (9 cas)
- RTX A6000 : résistances arrachées près du BIOS (NWR-020) ; A2000 : diode manquante, cœur en court-circuit (NWR-032) ; Quadro RTX 8000 : puces en court-circuit dont régulateur 3,3 V aux (NWR-074).
- A40 : driver MOSFET défaillant faisant couper le contrôleur (NWR-023) ; CMP 170HX : U-gate d'activation du cœur arraché (NWR-012).
- RTX PRO 6000 Blackwell : waterblock → bobines et condensateurs arrachés (NWR-022), court 1,8 V et problème sous le cœur (NWR-055) ; connecteur/bobine/nappe d'affichage (NWR-054) ; RTX PRO 4000 : reball du cœur (NWR-006).
- V100 : connecteur d'alimentation absent (NWR-028) ; H200 : broches sense du connecteur (NWR-068).

## AMD RX 6000 / 7000 (10 cas)
- **7900 XTX : U-gate au dos arraché** lors de l'insertion, par le dissipateur NVMe de la carte mère ou un objet sous le capot (NWR-038, NWR-052).
- **Mémoire** : puce F0 près du crochet PCIe (NWR-041), condensateur en court-circuit sur le rail 0,75 V après chute (NWR-019), W7800 perte d'affichage intermittente → reball des mémoires du bas (NWR-069).
- **Cœur mort (chiplets)** : plusieurs cas non réparables, souvent avec un test mémoire lent ou sans erreur (NWR-040, NWR-064, NWR-065, NWR-077). Tony dit que les 6800/6900 qui postent mais plantent ont souvent un cœur mort.
- Défaut d'usine : composant non soudé sous un driver MOSFET (NWR-039).

## Motifs transversaux
- Court-circuit sur un rail → injection de tension + caméra thermique pour trouver le composant (driver MOSFET, condensateur, puce).
- Fusible grillé, fissuré ou devenu résistif.
- Composants arrachés par waterblock, transport, insertion, vis trop longues.
- Erreurs mémoire → puce mémoire, résistances autour, ou pads sous le cœur.
- Affaissement / flexion → pads arrachés sous le cœur ou la mémoire.
- Switch BIOS sale, BIOS corrompu.
- Problèmes thermiques : pads, mastic, chambre à vapeur.
