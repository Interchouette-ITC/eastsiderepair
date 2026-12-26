# Outils et techniques de NorthWestRepair

Tout ce qui suit vient des transcriptions (sous-titres automatiques) des vidéos cataloguées dans `cases.json`. Les numéros NWR-xxx renvoient à ces cas. Quand une valeur (température, tension) n'est pas dite dans la vidéo, elle n'est pas inventée ici.

## 1. Diagnostic de base (toujours dans cet ordre)

1. **Lire la note du client, puis ne pas s'y fier aveuglément.** Il relit parfois la note après coup et découvre un autre symptôme (W7800, xRsEug7vwcY).
2. **Mesurer les résistances vers la masse** sur les rails principaux, carte hors tension : 12 V (slot et connecteurs, via les shunts et fusibles), 5 V, 3,3 V, 1,8 V, 1,2 V, PEX, mémoire, cœur (NVVDD / MSVDD), et côté AMD 0,75 V, VDDCI, SOC, VPP, GFX.
   - Valeurs « normales » citées : PEX ~6 ohms (3090), ~7 (A2000), 12 (3070 Ti), 27-31 (5090) ; mémoire ~4-5 ohms (5090), ~3,2 (CMP 170HX), ~6 (A40, Samsung), 50-80 (4070) ; cœur ~0,1-0,3 ohm (attention : un cœur a une résistance naturellement très basse, il faut un multimètre capable de mesurer les milliohms).
   - Mesurer entre le slot PCIe et la bobine vérifie d'un coup le shunt, le fusible et la bobine (o_6HaUzr0uI).
3. **Continuité / buzzer sur les fusibles.** Un fusible grillé ne bipe pas ; un rail sain bipe avec une courbe qui monte pendant que les condensateurs se chargent (ecMrQzIn3b8). Un fusible peut aussi devenir une résistance de quelques centaines d'ohms sans couper, ou être fissuré à l'intérieur : le ponter pour tester (cHOFRilFcSM, o_6HaUzr0uI).
4. **Inspection au microscope** : composants arrachés (bords, coins, autour des trous de fixation, surtout après waterblock), rayures, fissures, corrosion, traces de reflow (flux sous le cœur), billes de soudure sorties sur le côté d'un driver MOSFET (= MOSFET claqué, QV_12agqNOg, ecMrQzIn3b8). Regarder sous un angle pour voir une pièce manquante (v5r8ZbcRgK8).
5. **Mise sous tension contrôlée** avec une alimentation de banc à limite de courant, en regardant le courant consommé : très faible = rail manquant ou fusible ; instable = problème intermittent ; coupure de l'alim = court-circuit.
6. **Mesurer les tensions présentes / absentes** et suivre la séquence d'allumage : 12 V → 5 V (+ power good) → 3,3 V de séquence → 1,8 V → 1,2 V → PEX / mémoire / cœur. Vérifier sur chaque régulateur : VIN (12 V), VCC, enable, sortie, power good.
7. **Test mémoire (MODS / MATS)** sous Linux pour identifier la puce ou le canal en erreur (A0, A1, B0, C0, D0, F0…). Relancer plusieurs fois : une erreur peut n'apparaître qu'au 2e passage (Sv6uuTFfm6I). Un test lent mais « réussi » est un signal d'alerte (HSTWmQMkZEw).
8. **Testeur de lignes de données PCIe** (petit testeur à LED) : vérifie la continuité des 16 lignes, et aide à repérer de mauvaises soudures sous le cœur. Il ne montre que la continuité, pas la qualité du signal (YRG0CkS4p0k). Tester avec un riser x1 ou un riser inversé permet d'isoler une ligne (fJwvEIgEkFQ).

## 2. Multimètre : modes utilisés

- **Résistance** vers la masse, et comparaison avec une carte donneuse ou avec le composant voisin identique (p5-XHB6m-PY : 360 ohms voisins contre 6K ; 9VmZVgqWtzQ : 120 ohms attendus contre ~800).
- **Mode diode / chute de tension** : comparer les rails 12 V entre eux (courbes identiques = OK), lire les broches d'un PMIC (MGFoto5VBk0, tklaBHjFcyw).
- **Mode tension** sous alimentation pour suivre la séquence et le power good.
- **Continuité sous tension** : il utilise un multimètre dont le buzzer détecte une broche tirée à la masse par la logique, là où d'autres multimètres affichent un faux court-circuit (t0Nq_AwsiDc).
- **Milliohmmètre** pour les résistances très basses sous le cœur (iKhBmLbaoJQ : 0,23 / 0,458 ohm).
- **Capacimètre** pour identifier la valeur des condensateurs donneurs (LVakanQD9gc).
- Pointes de sonde bien aiguisées (papier de verre), sinon lectures fausses (o_6HaUzr0uI).
- Pour mesurer une résistance du diviseur de feedback, il la dessoude pour la mesurer hors circuit (oR_U9jW2c54).

## 3. Injection de tension + caméra thermique (pour trouver un court-circuit)

- Principe : injecter une tension basse dans le rail en court-circuit ; le composant en court-circuit chauffe et apparaît à la caméra thermique.
- Tensions citées : 1 V au départ, puis 1,3 V, 1,8 V, parfois jusqu'à 12 V si rien ne chauffe (o_6HaUzr0uI). Parfois il faut laisser la tension appliquée un moment, ou augmenter le courant, pour que les condensateurs chauffent (o_6HaUzr0uI, EzqlYgpisPk).
- Injecter **après le fusible** quand celui-ci est grillé (ecMrQzIn3b8). Injecter dans le shunt ou la bobine du rail.
- Protéger la sortie du rail en la mettant à la masse pendant l'injection (Ikv48DAdIoo).
- Limiter le courant pour ne pas abîmer le circuit si quelque chose claque.
- Regarder aussi **au dos** de la carte (6UzehYqv7n0) et avec une lentille macro.
- La caméra thermique sert aussi **carte sous tension normale** : repérer un étage d'alimentation qui ne chauffe pas (phase morte), une puce anormalement chaude (KvsvqIGQaVA : petite puce à 84 °C), la moitié des puces mémoire qui ne chauffent pas (iKhBmLbaoJQ), ou surveiller qu'un composant remplacé ne chauffe pas à la première mise sous tension (MGFoto5VBk0 : puce soudée à l'envers = court-circuit).

## 4. Forcer ou isoler un signal

- **Forcer l'enable** d'un régulateur en injectant ~1,3 V sur sa broche enable pour voir si le rail peut démarrer (GJCYav0RzOA, oZlkXi1oAD8).
- **Soulever une résistance** pour séparer deux parties d'un circuit et savoir de quel côté vient le court-circuit ou le signal tiré à la masse (lzKnpMOzWAY, IqRT_ApVlx4, KvsvqIGQaVA).
- **Déconnecter les driver MOSFET un par un** de la résistance TMON pour trouver celui qui fait couper le contrôleur (8gYMsbAeQq8).
- **Retirer une diode de protection** pour voir si elle déclenche une protection (ubwtPi07wak, sans succès dans ce cas).
- Suivre les chaînes d'activation (enable, power good, DRVON, U-gate) avec un **boardview** et parfois la datasheet (ubwtPi07wak, IqRT_ApVlx4).
- Dongle MPS pour lire les alertes d'un contrôleur MPS (8gYMsbAeQq8).

## 5. Oscilloscope

- Vérifier que chaque phase / driver MOSFET produit bien son signal, même après remplacement : un MOSFET remplacé peut être mort sans être en court-circuit (QV_12agqNOg).
- Comparer le PWM du contrôleur (Ikv48DAdIoo), vérifier les phases après réparation (ecMrQzIn3b8, 8gYMsbAeQq8).

## 6. Soudure, air chaud, préchauffage

- **Préchauffeur** : il l'utilise presque toujours pour réduire le choc thermique, surtout pour les condensateurs électrolytiques et les grosses masses de cuivre (vkb0buscnxc, 2Q2-MpMRYuA, K46yfO3hbRs, lyZFIBEY_1k). Il déconseille un fer à 500 °C sur un condensateur relié à la masse (0cA1hO7WV3E).
- **Air chaud** pour retirer/poser les composants CMS, MOSFET, régulateurs ; parfois deux stations en même temps pour aller plus vite et limiter les dégâts (o_6HaUzr0uI). Il mentionne éviter 400-450 °C.
- **Soudure basse température (low-melt)** : surtout pour retirer les condensateurs traversants et parfois les connecteurs d'alimentation (EzqlYgpisPk, t0Nq_AwsiDc).
- **Tresse à dessouder et pompe à dessouder** (Hakko) ; éviter une grosse panne pour trésser un cœur AMD, qui peut arracher un pad (mOgiWhhzQbA, 9Tfts8yFW38).
- **Soudure au plomb** pour les remplacements et reballs (plus facile, fond plus bas) ; une puce ressoudée sans plomb par un RMA a été rebillée au plomb (1alAiTouG_Y#2).
- **Pré-étamer** les puces neuves ; méfiance envers les puces neuves fausses ou d'occasion (tklaBHjFcyw, bBLaPBWTyfc).
- Ne pas refroidir brutalement une puce juste soudée (o_6HaUzr0uI).

## 7. Flux

- Il n'utilise pas un seul flux pour tout : « un flux fait bien une chose, un autre une autre ».
- **Black Horse** : apprécié parce qu'il se nettoie très facilement (à l'alcool), utile pour les réparations de pistes et de pads ; pas forcément le meilleur en fluidité (t0Nq_AwsiDc, k77kSkw9H2Q).
- Flux bon marché type Kingbo pour le nettoyage et la préparation, où l'on en met beaucoup.
- Certains flux deviennent liquides sous l'air chaud et s'envolent (Mechanic, flux de micro-soudure) ; d'autres durcissent et deviennent difficiles à essuyer.
- Flux corrosif pour souder vite et à basse température des broches de connecteur (YQbbBSp5jis).
- Nettoyage : alcool, brosse, soufflette ; résidus de silicone des pads retirés au nettoyant contact.

## 8. Reball, reflow, cuisson

- **Reball** = retirer la puce (cœur ou mémoire), nettoyer, reposer des billes neuves avec un pochoir, ressouder. Utilisé pour : pads arrachés sous le cœur ou la mémoire, microfissures, erreurs mémoire sur les puces de coin, cartes ayant subi un waterblock ou un affaissement.
- **Reflow** (réchauffer sans retirer) : il le considère comme la pire réparation pour les cartes modernes sans plomb (4N5iT1xBfnk) et dit de fuir les ateliers qui le font (kXWbkr2lqCQ). Il ne refait jamais le reflow d'un cœur qu'il n'a pas lui-même rebillé, à cause du vrillage de la carte (k77kSkw9H2Q). Il a pourtant utilisé un reflow avec flux pour finir une RTX 6000 Pro (PIt_02rTgx0).
- **Cuisson (baking)** d'un cœur 4090 : échec, cœur mort (PapmaDM8AII).
- Règles empiriques citées : puce mémoire **du milieu** en erreur → vérifier d'abord les résistances autour ; puce **de coin** → souvent reball du cœur ou de la puce (p5-XHB6m-PY). Si l'erreur suit la puce quand on la remplace, c'est la puce (9VmZVgqWtzQ) ; si elle reste après reball de la puce, regarder sous le cœur (m8LOHRg81F0).
- Risques du reball : condensateurs voisins tués par la chaleur (iY1X1_GXxaE), nouveau court-circuit apparu après reball (PIt_02rTgx0), mémoire Micron des FE 3090 qui peut se mettre en court après un reball du cœur (erwFSfK6Ibk), court-circuit 3,3 V sur les cœurs 7900 XTX (HSTWmQMkZEw).
- Garder la carte plate : les cartes peuvent bomber au milieu ou être vrillées ; il a un support réglable pour compenser le vrillage (ubwtPi07wak).

## 9. Réparation de pads, pistes et PCB fissurés

- **Pads arrachés** : tester les pads suspects en les poussant doucement avec un fer propre (un pad lâche se détache) (9Tfts8yFW38) ; vérifier la continuité d'un pad vers la masse (gas6Vbbhcpg) ; reconstruire avec des pads de remplacement ou leurs « queues », ou ponter par un fil.
- **Fils de pontage** : 35 AWG pour les pistes d'alimentation, 40 AWG pour les signaux ; brûler le vernis du fil dans la soudure (eefe7j0TWqk, aKn7wkcGPhM). Fil 0,02 mm pour les pistes internes (oZlkXi1oAD8).
- **PCB fissuré** : meuler couche par couche en photographiant chaque couche pour retrouver les pistes coupées ; alcool comme fluide de coupe ; carte inclinée pour évacuer la poussière de cuivre (eefe7j0TWqk, oZlkXi1oAD8).
- **Via fissuré** : goutte de soudure pour reconnecter (FqImiDAprJk).
- **Masque UV** : masque jaune dur pour la restauration de pads BGA ; masque transparent qui ramollit à chaud, pour fixer des fils ou décorer, retirable à la chaleur (9Tfts8yFW38). **Résine UV transparente** pour protéger une zone exposée (rampe qui fait glisser un objet) ou empêcher le mastic thermique de passer sous les puces (a_0s5TYqsgk, aKn7wkcGPhM, PJmwQ6q3Zh0).
- **Doigts PCIe** : recoller un doigt délaminé à la cyanoacrylate (attention, la chaleur la décolle), greffer un pad prélevé sur un donneur (FqImiDAprJk) ; redorer des doigts corrodés (QoWOYNPwqwE).

## 10. BIOS

- **Switch BIOS** sale ou oxydé : peut empêcher le post ou provoquer une plainte BIOS ; le nettoyer ou l'actionner plusieurs fois (vkSna4cbLwg, 9VmZVgqWtzQ, gas6Vbbhcpg).
- **Reflash** du BIOS quand il est corrompu ou vide (iKhBmLbaoJQ, MGFoto5VBk0). Retirer la puce pour la flasher : en circuit, la protection contre les surintensités du programmateur peut refuser (rM1hAbNIvw4, mOgiWhhzQbA).
- Microcontrôleur LED/ventilateurs EVGA : flash avec l'outil MCU, puis remise à zéro dans Precision X (bBLaPBWTyfc).

## 11. Nettoyage et thermique

- **Mastic thermique (putty)** : il ne l'aime pas car il s'infiltre sous les puces et gêne les réparations futures ; nettoyage au couteau plat, bain de kérosène, ultrasons (vkSna4cbLwg, -2x0fYSSmbc).
- **Pads** : choisir l'épaisseur ; si le cuivre du refroidisseur et le métal autour sont sur le même plan → pads 2 mm ; driver MOSFET 0,25 mm plus bas → 2,25 mm (dr3ynNJgHTo). Pads trop épais ou manquants = mauvais contact et flexion (Wcx5F9WKeAE, F0rjLXrDq68#1).
- **Contrôle des pads mémoire** : sur Nvidia, le hotspot est en général 10-15 °C au-dessus du cœur ; si la mémoire dépasse le hotspot de 5-10 °C, changer les pads (t0Nq_AwsiDc).
- **Chambre à vapeur défaillante** : température qui monte progressivement, 15-20 °C de plus qu'une carte identique (PIt_02rTgx0, MOp596LwYOI, DB1KkQsZe5Q).
- **Hotspot** : une carte peut surchauffer au hotspot sans que la température du cœur l'indique (eXlVnZHgVgU).
- Backplate chaude après 5 min de FurMark = elle évacue bien la chaleur (t0Nq_AwsiDc).

## 12. Sécurité et bonnes pratiques citées

- Ne jamais remettre sous tension une carte en court-circuit sans limite de courant ; surveiller à la caméra thermique à la première mise sous tension après une réparation.
- Connecteurs d'alimentation fondus : câbles mal enfoncés (t0Nq_AwsiDc) ; risque d'incendie.
- Vis trop longues (support anti-affaissement, waterblock) qui percent le PCB (lzKnpMOzWAY, QqEw7wYhEqU, PJmwQ6q3Zh0).
- Les fusibles protègent la carte ; certaines cartes n'en ont pas (Zotac série 30, Asus Strix 3090, MSI série 50 selon lui).
- Métal liquide : conducteur, peut se répandre sous les puces (rM1hAbNIvw4).
- Liquides renversés : corrosion, plusieurs courts-circuits successifs (QoWOYNPwqwE, 7mr_7WNEURk, K46yfO3hbRs).
- Kérosène : inflammable. Flux : fumées (il utilise une aspiration).
- Avant d'envoyer une carte : essayer un autre PC, un autre riser, vérifier les câbles (6SsCilVBFc8).
