---
title: Utilisation
layout: default
parent: Accueil
nav_order: 2
---

# Utilisation
{: .no_toc }

## Table des matières
{: .no_toc .text-delta }

1. TOC
{:toc}

---

## La fenêtre

La fenêtre affiche vos appareils et permet de choisir leurs codecs et leurs réglages. Lancez **BlueCaster** depuis le menu Démarrer, ou exécutez `bluecaster.exe`.

- Le menu de gauche mène aux écrans décrits ci-dessous : Accueil, Codecs, Périphériques audio, Adaptateur, Diagnostic, Paramètres et À propos.
- Le mode développeur ajoute **Développeur**, ainsi que **Mélangeur de volume** quand vous y activez le mélangeur.
- Quand la fenêtre est étroite, le menu se réduit à des icônes.

{: .note }
Fermer la fenêtre n'arrête pas la diffusion. La fenêtre n'est qu'une vue de `bluecaster-core.exe`, qui continue de s'exécuter en arrière-plan (voir [Zone de notification et volet](#tray)).

### Accueil

L'Accueil affiche une carte par appareil audio enregistré, côte à côte, avec son état et sa batterie. La carte de l'appareil connecté ajoute les commandes utiles pendant l'écoute.

- **Connecter** / **Déconnecter** sous chaque carte. Un seul appareil peut être connecté à la fois : **Connecter** sur un autre appareil déconnecte l'appareil actuel et connecte le nouveau.
- **Volume** : le volume du casque (voir [Volume](#volume)).
  - Cliquez sur le haut-parleur pour couper le son (BlueCaster envoie du silence), puis de nouveau pour le rétablir.
  - Sur les cartes des autres appareils, le curseur est désactivé.
- **Codec** : la carte de l'appareil connecté affiche le codec utilisé, sous forme de liste, et son débit.
  - La liste permet d'en changer rapidement, par exemple entre un codec pour les jeux et un autre pour la musique. Elle contient les codecs que l'appareil prend en charge, par leur nom seulement, comme dans [Codecs](#codecs).
  - La liste affiche le codec utilisé, y compris quand la **sélection automatique** est activée.
  - Choisir un codec désactive la sélection automatique. Réactivez-la dans Codecs.
  - Le choix s'applique aussitôt : l'appareil se reconnecte avec le nouveau codec. Comme dans Codecs, le choix suivant attend la fin de la reconnexion.
  - Si un autre codec que celui que vous avez choisi est utilisé, la ligne du codec en donne brièvement la raison, p. ex. **aptX Adaptive (Opus non pris en charge)** (ou *déjà utilisé*). Au bout de quelques secondes, il ne reste qu'un signe d'avertissement (survolez-le pour voir la raison), et la ligne d'état indique simplement **Connecté**.
- **Qualité de liaison** : un petit graphique sur la carte de l'appareil connecté, pendant la diffusion.
- **Source de sortie** : elle se choisit dans **Périphériques audio**. Si cette source est une application qui n'est pas encore lancée, la carte l'indique.
- **AirPods** (expérimental ; en mode développeur uniquement tant qu'il n'a pas été testé avec de vrais AirPods) :
  - La carte affiche la batterie de chaque écouteur et du boîtier.
  - **Contrôle du bruit** propose les modes de votre modèle : **Désactivé**, **Réduction du bruit**, **Transparence**, **Adaptatif**.
  - BlueCaster lit ces informations par le canal de contrôle propre aux AirPods, quelques secondes après le début de la diffusion.
- **Erreurs** : elles affichent leur cause et, s'il existe, un bouton qui corrige le problème (**Remplacer par le pilote WinUSB**, **Ouvrir la page de téléchargement**, **Redémarrer le Bluetooth**, **Réessayer**, **Codecs**, **Périphériques audio**, ...).
- **Messages** au-dessus des cartes, affichés jusqu'à ce que vous les fermiez :
  - un avertissement quand un autre adaptateur Bluetooth est actif dans Windows
  - un message quand des écouteurs OPPO ont activé le Hi-Res (voir [OPPO Hi-Res](#oppo-hi-res))

La barre latérale affiche les mêmes informations pour chaque appareil, sur tous les écrans. Le volet de la zone de notification les affiche pour l'appareil connecté.

### Codecs {#codecs}

Codecs définit le codec de chaque appareil et ses réglages. Les valeurs par défaut donnent le meilleur son : la plupart des appareils n'ont besoin de rien d'autre que **Auto**.

#### Cartes de codec {#codec-cards}

- Chaque appareil audio enregistré a sa propre section. L'en-tête montre un point (vert tant que l'appareil est connecté), le nom de l'appareil et les étiquettes **Associé** / **Audio**. L'adresse figure dans **Périphériques audio**.
- Viennent ensuite les cartes de codec de l'appareil, de la meilleure qualité sonore à la moins bonne, sauf si vous changez leur ordre.
- Chaque carte a trois barres : qualité sonore, faible latence et stabilité.
- Chaque carte indique si l'appareil a proposé le codec lors de sa dernière connexion : **Pris en charge** (marque verte) ou **Non pris en charge** (marque rouge).
- **Afficher uniquement les codecs pris en charge** (activé par défaut) masque les codecs qu'un appareil n'a pas proposés. Toutes les cartes affichées sont alors prises en charge, et aucune ne porte donc l'étiquette **Pris en charge**. Désactivez l'interrupteur pour afficher les codecs pris en charge et non pris en charge.
- Interrupteur activé, un appareil qui ne s'est jamais connecté (par exemple un appareil importé de Windows) n'affiche que la carte **SBC**, que tout appareil audio Bluetooth possède, plus un éventuel codec choisi pour lui. Ses autres cartes apparaissent après la première connexion, ou quand vous désactivez l'interrupteur.
- Les écouteurs Huawei et Honor gardent leur carte **LDAC**, marquée **Non confirmé**, jusqu'à ce qu'ils annoncent LDAC. Ces écouteurs peuvent n'annoncer LDAC qu'une fois LDAC choisi.
- Le mode faible latence d'aptX Adaptive a sa propre carte, **aptX Adaptive LL**, à côté d'**aptX Adaptive**. Auto ne la choisit jamais.
- Un appareil LE Audio (expérimental) a deux cartes, **LC3** et **LC3 LL** (voir [LE Audio](#le-audio)). Comme pour les codecs d'appel, leur **...** affiche les mêmes champs que pour les autres codecs, mais en lecture seule.

#### Sélection automatique {#auto-select}

**Sélectionner automatiquement le codec pris en charge de meilleure qualité** est un seul réglage pour tous les appareils, en haut de la page. Il est activé par défaut.

- Chaque appareil utilise le codec de meilleure qualité qu'il prend en charge, dans cet ordre : LHDC V5 > LDAC > aptX Adaptive > Opus > aptX HD > aptX > aptX LL > AAC > SBC XQ > SBC.
- La sélection automatique utilise les réglages par défaut, comme **Auto** dans les réglages d'un codec : haute qualité, 24 bits si le codec le permet, et 48 kHz.
- Si l'appareil n'a pas 48 kHz, la sélection automatique utilise une autre fréquence que l'appareil annonce, 44,1 kHz en premier. BlueCaster rééchantillonne l'audio depuis la fréquence de Windows.
- Les cartes sont en lecture seule, sauf leur ordre (voir [Ordre des codecs](#codec-order)). Auto prend la première carte que l'appareil prend en charge.
- Le codec utilisé, ou celui que la sélection automatique choisira, est mis en évidence.
- Un clic sur une carte ou sur son **...** demande s'il faut désactiver la sélection automatique (**Désactiver la sélection automatique** / **Annuler**). Une fois la sélection automatique désactivée, la carte cliquée est choisie, et son **...** ouvre les réglages de ce codec.
- Désactivez la sélection automatique pour choisir vous-même le codec et les réglages de chaque appareil. Un appareil sans codec choisi garde le choix de la sélection automatique.
- Tant que la sélection automatique est activée, BlueCaster conserve pour plus tard le codec choisi pour chaque appareil.

#### Choisir un codec {#choosing-a-codec}

Sélection automatique désactivée, cliquez sur une carte pour choisir le codec de cet appareil.

- Le choix est enregistré aussitôt, et un appareil en cours de diffusion se reconnecte avec le nouveau codec.
- Les cartes, ainsi que les listes de codecs de l'Accueil et du volet de la zone de notification, attendent la fin de la reconnexion avant d'accepter un nouveau choix. Une série de clics rapides n'interrompt donc pas une connexion en cours d'établissement.
- Un changement de codec n'affiche pas de notification de connexion, contrairement à la connexion d'un appareil.
- Vous pouvez aussi choisir une carte que l'appareil ne prend pas en charge (affichée quand **Afficher uniquement les codecs pris en charge** est désactivé). BlueCaster demande quand même ce codec à l'appareil.
- Si l'appareil le refuse, la connexion s'arrête avec une erreur qui le signale. Choisissez une autre carte, ou activez la sélection automatique.
- Chaque fois que le codec arrête une connexion, l'Accueil, la barre latérale, le volet de la zone de notification et l'info-bulle de l'icône en donnent la cause en quelques mots, p. ex. *LDAC non pris en charge*. L'appareil peut ne pas prendre en charge le codec, le refuser ou l'utiliser pour une autre source.
- Choisir une autre carte ou d'autres réglages pour cet appareil, ou activer la sélection automatique, reconnecte l'appareil.
- Si vous avez choisi un codec que l'appareil proposait et que l'appareil cesse ensuite de le proposer (par exemple des écouteurs passés à un autre codec), BlueCaster se replie sur la première carte, dans l'ordre de l'appareil, que celui-ci prend en charge. C'est le meilleur codec pris en charge, sauf si vous avez changé l'ordre (voir [Codec choisi explicitement mais non proposé](#codec-fallback)).

#### Ordre des codecs {#codec-order}

- Faites glisser les cartes d'un appareil pour classer ses codecs dans votre propre ordre. Le curseur prend la forme d'une main tant que le bouton de la souris est maintenu.
- Sélection automatique désactivée, vous pouvez aussi appuyer sur Alt et une touche fléchée sur une carte.
- Chaque appareil garde son propre ordre.
- BlueCaster utilise la première carte prise en charge pour la sélection automatique, pour un appareil sans codec choisi, et à la place d'un codec choisi que l'appareil ne prend pas en charge.
- FastStream et Opus 05 ne servent que si vous les choisissez, quelle que soit leur place. Opus 05 est la carte **Opus (PipeWire)**, affichée en mode développeur uniquement. Sans le mode développeur, Opus 05 n'est pas utilisé, même s'il est choisi.
- **Réinitialiser l'ordre des codecs** rétablit l'ordre par défaut. Ce bouton n'apparaît que lorsque les cartes affichées ne sont pas dans l'ordre par défaut. Les remettre en place à la main rétablit aussi cet ordre.
- Si un nouvel ordre change le codec avec lequel un appareil diffuse, l'appareil se reconnecte.

#### Réglages par codec {#codec-settings}

**...** sur une carte ouvre les réglages de ce codec. La sélection automatique ne les utilise jamais.

- Les modifications s'appliquent aussitôt.
- Pour le codec utilisé, la modification est enregistrée et l'appareil se reconnecte avec elle. Deux modifications ne demandent pas de reconnexion : le **Bitpool**, qui change pendant l'écoute, et l'interrupteur ci-dessous quand le flux serait établi de la même façon dans les deux cas.
- Pour un autre codec, la modification est conservée jusqu'à ce que ce codec soit choisi.
- Chaque codec garde ses propres réglages, de même qu'aptX Adaptive et aptX Adaptive LL. Si vous passez à un autre codec puis revenez, vous les retrouvez.
- Seules sont proposées les options que le codec prend en charge et que l'appareil a annoncées lors de sa dernière connexion.
- **Afficher seulement les options prises en charge par *appareil***, en haut, est activé par défaut et s'affiche une fois que l'appareil a annoncé ses options. Désactivez-le pour voir tout ce que le codec permet, comme une fréquence d'échantillonnage, une profondeur de bits, une qualité ou un bitpool que l'appareil n'a pas annoncés (marqués *(non pris en charge)*).
- L'appareil peut refuser ces options supplémentaires. La connexion s'arrête alors avec une erreur qui le signale.
- Quand vous réactivez l'interrupteur, tout ce que l'appareil n'a pas annoncé revient à Auto.

Les réglages :

**Qualité**

| Codec | Qualité |
|:------|:--------|
| LDAC | **Haute** / **Moyenne** / **Basse** (990 / 660 / 330 kbps) |
| LHDC V5 | **Haute** / **Moyenne-haute** / **Moyenne** / **Basse** (1000 / 900 / 500 / 400 kbps, les quatre niveaux d'Android). Grisée quand l'ABR de LHDC V5 est activé : l'ABR reste à 400 kbps ou moins |
| aptX Adaptive | **Haute**. Le mode faible latence a sa propre carte, **aptX Adaptive LL** : 265 kbps, 48 kHz, sans ABR (voir [aptX Adaptive](#aptx-adaptive)) |
| AAC, Opus, Opus 05, SBC, SBC XQ | Un seul niveau, **Haute**, affiché et non choisi : le débit le plus élevé que l'appareil accepte. L'ABR ou le VBR, s'ils existent, le font encore varier. SBC et SBC XQ affichent le débit qui découle de leur bitpool et de leur structure de trames |
| aptX, aptX HD, aptX LL, FastStream | Un débit fixé par le codec |

Les débits d'AAC et de LHDC V5 restent dans le maximum annoncé par l'appareil.

**Débit adaptatif (ABR)**

- Pour LDAC, LHDC V5, aptX Adaptive, SBC et SBC XQ (voir [ABR](#abr)).
- AAC a le **VBR** à la place.

**Faible latence** (LHDC V5, sur les appareils qui l'annoncent)

- Le son arrive plus tôt au casque.
- Avec ABR désactivé, le débit descend tant que la connexion ne suit pas (1000, 900, puis 500 kbps). Le débit remonte après une minute sans problème.
- Les paquets sont abandonnés après 100 ms dans la file d'envoi au lieu de 350 ms. Une connexion faible provoque ainsi une courte coupure plutôt qu'un délai durable.

**Fréquence d'échantillonnage**

- Auto vaut 48 kHz ou, si l'appareil n'a pas 48 kHz, une autre fréquence que l'appareil annonce (44,1 kHz en premier).
- Auto affiche la fréquence obtenue, p. ex. *Auto (48000 Hz)*.
- Auto ne choisit jamais 96 kHz : 96 kHz ajoute de la latence et pose plus de problèmes de compatibilité, sans gain audible (Windows mixe en 48 kHz). Pour utiliser 96 kHz, choisissez-le ici.
- Seules les fréquences annoncées par l'appareil sont proposées. LHDC V5 n'a pas de 88,2 kHz. aptX Adaptive ne propose 96 kHz qu'à un appareil qui l'annonce (voir [aptX Adaptive](#aptx-adaptive)).
- Un appareil qui n'annonce qu'une fréquence affiche celle-ci, sans Auto.

**Profondeur de bits**

| Codec | Profondeur de bits |
|:------|:----------|
| LDAC, LHDC V5 | 16 ou 24 bits, selon ce que l'appareil annonce. Auto : 24 bits (pour LHDC V5, seulement si l'appareil l'annonce) |
| aptX HD, aptX Adaptive | 24 bits |
| Les autres | 16 bits |

En LDAC, les 24 bits parviennent à l'encodeur sous forme d'échantillons 32 bits, comme avec l'option 32 bits d'Android. La profondeur de bits ne fait pas partie de la configuration LDAC : le casque reçoit donc le même flux dans les deux cas.

**Bitpool** (SBC, SBC XQ)

- Un curseur à deux poignées règle le bitpool minimal et le bitpool maximal, dans la plage annoncée par l'appareil.
- Le maximum est le bitpool utilisé.
- Le minimum est le bitpool le plus bas qui sera utilisé : le bas de la plage avec laquelle la connexion est établie, et la limite jusqu'où l'ABR peut descendre.
- **Auto** rétablit les deux : le maximum selon la qualité, le minimum selon l'appareil et l'ABR.
- La ligne en dessous indique le mode de canal, fixe pour chaque codec : joint stereo pour SBC, double canal pour SBC XQ.
- Le bitpool de SBC XQ va jusqu'à 47 à 44,1 kHz et 43 à 48 kHz, ou jusqu'à 53 avec **Afficher seulement les options prises en charge par *appareil*** désactivé.

**Structure des trames** (SBC et SBC XQ, en mode développeur uniquement)

- Règle les blocs, les sous-bandes, l'allocation des bits et, pour SBC, le mode de canal.
- Auto garde 16 blocs, 8 sous-bandes, Loudness et Joint stereo.
- Si l'appareil n'accepte pas une valeur, BlueCaster utilise Auto pour celle-ci à la connexion.
- Sur un appareil Sony testé par un utilisateur, 12 blocs déforment le son et peuvent provoquer une déconnexion. La sortie de l'encodeur se décode pourtant correctement, et les autres nombres de blocs fonctionnent bien.
- Vos choix restent enregistrés, mais ne sont pas utilisés tant que le mode développeur est désactivé.

#### OPPO Hi-Res {#oppo-hi-res}

Les écouteurs OPPO peuvent diffuser LHDC V5 à un débit plus élevé une fois le Hi-Res activé.

- Quand LHDC V5 diffuse vers des écouteurs OPPO qui annoncent un débit maximal pour LHDC V5, BlueCaster leur demande une fois d'activer le Hi-Res. Cela vaut que LHDC V5 ait été choisi par vous ou par la sélection automatique, mais pas avec la qualité **Basse** ni avec l'ABR.
- Les écouteurs se reconnectent une fois pour cela, et l'Accueil vous signale quand le Hi-Res a augmenté leur débit.
- Le Hi-Res reste ensuite activé dans les écouteurs. Si le Hi-Res n'a pas augmenté le débit, BlueCaster le désactive de nouveau.
- En mode développeur, **Redemander le Hi-Res**, dans les réglages de LHDC V5, oublie ce que l'appareil a annoncé et le fait que BlueCaster a déjà fait la demande. La connexion suivante la refait.

#### Codecs d'appel {#call-codecs}

Tant que le micro d'un appareil classique est ouvert (voir [Périphériques audio](#audio-devices)), les cartes affichent les codecs d'appel que l'appareil peut utiliser, à la place de ses codecs de musique : LC3 (32 kHz), mSBC (16 kHz) et CVSD (8 kHz). Le codec actif est sélectionné.

- En sélection automatique, la liaison d'appel choisit le meilleur codec pris en charge des deux côtés. Un clic sur une carte demande s'il faut désactiver la sélection automatique.
- Sélection automatique désactivée, cliquez sur une carte pour choisir le codec d'appel. Le micro se rouvre avec ce codec, ou avec le codec inférieur suivant si le casque ne le prend pas en charge.
- **...** affiche les réglages des codecs d'appel, en lecture seule.
- Tant que la sélection automatique est activée, le codec d'appel choisi est conservé pour plus tard.
- Avec **Afficher uniquement les codecs pris en charge**, les codecs que le casque ne prend pas en charge sont masqués.
- Quand le micro se ferme, les cartes de musique reviennent.

Tant que le micro d'un appareil LE Audio est ouvert, une carte **Micro** (LC3, mono) apparaît après ses cartes de musique.

- Sélection automatique désactivée, le **...** de la carte règle la fréquence d'échantillonnage du micro parmi celles que le casque prend en charge. **Auto** prend la première. Un changement de fréquence reconnecte l'appareil.
- En sélection automatique, la carte affiche la fréquence utilisée.

<details markdown="1">
<summary>Fichier de paramètres et versions précédentes</summary>

- BlueCaster garde une entrée par appareil dans `profiles.json` : le codec de l'appareil, les réglages de chaque codec et son ordre des codecs.
- Dans ce fichier, l'entrée s'appelle « *appareil* | *codec* ». La fenêtre et le menu de la zone de notification n'affichent que le nom de l'appareil.
- Si vos réglages d'avant la 2.0.2 choisissaient un codec pour un appareil, la sélection automatique démarre désactivée.
- Une qualité enregistrée par une version précédente et que le codec n'a plus (Standard / Mobile d'aptX Adaptive, niveaux inférieurs d'AAC, ...) est chargée comme Haute.
- Un aptX Adaptive réglé sur Faible latence par une version précédente apparaît sur la carte **aptX Adaptive LL**.
- Les versions précédentes permettaient de créer plusieurs profils pour un même appareil. Au premier démarrage d'une version dotée de l'écran Codecs, BlueCaster garde le profil utilisé en dernier (sinon le premier) et y fusionne les autres.
- La fusion conserve les réglages de codec des autres profils (qualité, fréquence d'échantillonnage, profondeur de bits, ABR, configuration SBC) pour leurs codecs. Leurs noms, sources de sortie et tailles de paquets ne sont pas conservés.
- Le `profiles.json` d'origine est enregistré une fois sous `profiles-before-codecs.json` dans le dossier des paramètres.
- L'**Ordre de la sélection automatique…** des préversions 2.0.2 (un ordre pour tous les appareils, en mode développeur) n'est plus utilisé : chaque appareil a désormais son propre ordre.

</details>

### Périphériques audio {#audio-devices}

Périphériques audio liste les casques et enceintes vers lesquels BlueCaster peut diffuser, chacun avec ses propres réglages.

#### Ajouter un appareil {#adding-a-device}

1. Mettez le casque en mode d'association.
2. Sous **Ajouter un appareil audio**, cliquez sur **Rechercher**. BlueCaster cherche pendant 30 secondes les appareils à proximité avec l'adaptateur USB et les affiche au fur et à mesure de leurs réponses. Si un appareil est connecté, BlueCaster propose de le déconnecter avant la recherche.
3. Cliquez sur **Ajouter** à côté de l'appareil. BlueCaster enregistre l'appareil et le connecte.

- **Arrêter la recherche** met fin à la recherche.
- Les appareils déjà associés à BlueCaster portent l'étiquette **Associé**.
- Si la recherche ne trouve pas un appareil, saisissez son adresse sous **Manuel :** et cliquez sur **Ajouter**. Les adresses sont mises en forme pendant la saisie ou le collage : `aa-bb-cc-dd-ee-ff`, `AABBCCDDEEFF` et `AA BB CC DD EE FF` deviennent toutes `AA:BB:CC:DD:EE:FF`.
- Le casque voit l'adaptateur sous le nom de votre ordinateur suivi de BlueCaster, p. ex. *Taro-PC (BlueCaster)*. Vous distinguez ainsi l'adaptateur de BlueCaster du Bluetooth de Windows.
- Si Windows a associé un appareil via un autre adaptateur, comme le Bluetooth intégré du PC, BlueCaster vous le signale d'abord (**Associé dans Windows** : supprimez-le dans Windows, ou cliquez sur **Ajouter quand même**).
- BlueCaster le signale aussi pour un appareil que Windows a associé via cet adaptateur. La configuration peut importer cette association (voir [Services et clés d'association](#shared-pairing)).
- Vous pouvez renommer ou supprimer un appareil enregistré.

{: .warning }
Supprimer un appareil efface aussi ses réglages et son association. Il faudra associer l'appareil de nouveau pour qu'il puisse se connecter.

#### Réglages de l'appareil {#device-settings}

Chaque appareil enregistré dispose de :

| Réglage | Rôle |
|:--------|:-------------|
| **Source de sortie** | L'audio que BlueCaster envoie à l'appareil (voir [Source de sortie](#output-source)) |
| **Définir comme sortie par défaut de Windows pendant la connexion** | En mode développeur, avec un périphérique virtuel ou un périphérique audio (voir [Sortie par défaut de Windows pendant la connexion](#default-output-while-connected)) |
| **Égaliseur** | Un égaliseur paramétrique pour le son envoyé à cet appareil (voir [Égaliseur](#equalizer)) |
| **Source d'entrée** | Le micro du casque, et **Définir comme entrée par défaut de Windows pendant la connexion** en mode développeur (voir [Source d'entrée](#input-source)) |

#### Source de sortie {#output-source}

- Choisissez **Sortie par défaut de Windows**, un périphérique de sortie sous **Sorties audio**, un périphérique virtuel ou une application (voir [Modes de capture](#capture-modes)).
- **Sortie par défaut de Windows** figure en tête de liste, à part, et c'est le choix par défaut pour un nouvel appareil. Cette option capture la sortie par défaut de Windows (nommée entre parenthèses), qui peut aussi être un périphérique virtuel.
- À côté de la liste figure le format dans lequel Windows mixe le périphérique capturé : fréquence d'échantillonnage et profondeur de bits, en lecture seule.
- Le format passe en ambre quand l'appareil diffuse dans un autre format. Si l'appareil n'est pas connecté, le format passe en ambre quand ses réglages de codec en demandent un autre. Une ligne en dessous indique alors les deux formats. La diffusion fonctionne quand même, avec une conversion.
- En dessous encore, une description explique ce que fait la source.

#### Source d'entrée {#input-source}

**Source d'entrée**, sur chaque appareil, envoie le micro du casque vers Windows pour les appels et le chat vocal.

- BlueCaster n'a pas de pilote audio propre. Le micro est donc joué dans un câble audio virtuel comme VB-CABLE.
- La liste nomme chaque câble d'après le côté depuis lequel les applications enregistrent (*CABLE Output* pour VB-CABLE). Choisissez ce côté comme micro dans vos applications.

À côté de la liste, choisissez un mode :

| Mode | Rôle |
|:-----|:-------------|
| **Désactivé** | Le micro est désactivé. La liste reste visible, mais grisée |
| **Auto** | N'ouvre le micro que lorsqu'une application enregistre depuis le câble : le reste du temps, la lecture garde toute sa qualité |
| **Activé** (mode développeur) | Garde le micro ouvert. Sans le mode développeur, un appareil réglé sur **Activé** se comporte comme sur **Auto** |

- **Désactivé** et le bouton micro de l'Accueil et du volet sont un seul et même réglage. Pour un appareil sur **Auto** ou **Activé**, **Désactivé** coupe le micro comme le bouton. BlueCaster mémorise le mode, et le bouton le rétablit.
- **Définir comme entrée par défaut de Windows pendant la connexion** (en mode développeur ; toujours activé quand le mode développeur est désactivé) fait du côté enregistrement du câble (*CABLE Output*) le micro par défaut de Windows tant que l'appareil est connecté.
  - Les applications qui enregistrent depuis le micro par défaut reçoivent alors le micro du casque, et **Auto** ouvre le micro pour elles.
  - À la déconnexion, l'ancien micro par défaut revient, sauf si vous en avez choisi un autre entre-temps.

#### Pendant que le micro est ouvert {#microphone-open}

- Un appareil Bluetooth classique joue par sa connexion d'appel : en mono, en qualité d'appel (CVSD, mSBC ou LC3, le meilleur que les deux côtés prennent en charge).
- Le codec de l'appareil est grisé pendant ce temps. Quand le micro se ferme, l'appareil revient à ce codec sans se reconnecter.
- Un appareil LE Audio continue de jouer en LC3 et envoie le micro en parallèle. La lecture passe alors à la fréquence d'échantillonnage du micro, 32 kHz en général.
- Un changement de mode reconnecte l'appareil. En LE Audio, Auto garde le micro ouvert.
- Certains casques peuvent refuser le micro, ou afficher un appel en cours alors qu'il n'y en a pas.

Avec **Auto** ou **Activé** et un périphérique choisi, une ligne **Micro :** sous le codec montre le micro tant que l'appareil est connecté ou en cours de connexion. Cette ligne figure dans la barre latérale, sur l'Accueil et dans le volet :

- Micro ouvert : son codec et sa fréquence, avec un point rouge (*Micro : mSBC 16 kHz*).
- Micro fermé : son mode, grisé.

Sur l'Accueil et dans le volet, le bouton micro à côté de cette ligne désactive le micro :

- Le bouton apparaît barré, le micro se ferme, un appareil classique revient à son codec et **Source d'entrée** affiche **Désactivé**.
- Un nouveau clic sur le bouton réactive le micro dans son mode précédent, tout comme choisir **Auto** ou **Activé** sous **Source d'entrée**.
- Le bouton est en pointillés tant qu'Auto attend une application.
- Le bouton affiche un signe d'avertissement si le micro n'a pas pu s'ouvrir. Survolez le bouton pour voir la raison.

#### Réglages du micro {#microphone-adjustments}

**Réglages du micro**, tout en bas, ouvre les réglages qui traitent le micro avant qu'il n'arrive aux applis. Quand **Source d'entrée** est sur **Désactivé**, la ligne est grisée.

| Réglage | Rôle |
|:--------|:-------------|
| **Utiliser les réglages du micro** | Active ou désactive tous les réglages. Interrupteur désactivé, le micro passe sans modification et les curseurs gardent leurs valeurs |
| **Gain** | Rend le micro plus fort ou plus faible (de -12 à +24 dB) |
| **Réduction du bruit** | Supprime les bruits de fond constants, comme un ventilateur ou un ronflement. Déplacez le curseur vers la droite pour une réduction plus forte, ou vers la gauche pour mieux conserver le son d'origine. Tout à gauche, elle est **Désactivée** |
| **Noise gate** | Coupe le micro tant qu'il reste sous le niveau choisi. Tout à gauche : **Désactivé** |

- Un limiteur empêche un micro amplifié de saturer.
- Les changements s'appliquent aussitôt, sans reconnexion.
- La réduction du bruit retarde le micro d'environ 20 ms. Tout désactivé, le micro passe sans modification.
- Le test **Micro** de **Diagnostic** enregistre le micro tel que les applis l'entendent.

#### Câbles pour le micro {#microphone-cables}

Un nouvel appareil démarre avec un câble pour le micro, si un câble est installé :

- Le câble est VB-CABLE s'il est installé, sinon le Hi-Fi Cable, sauf si ce câble est la **Source de sortie** de l'appareil.
- Un appareil classique démarre sur **Auto**, un appareil LE Audio sur **Désactivé** (en LE Audio, **Auto** garde le micro ouvert).
- Si le micro d'un appareil est activé mais n'a pas de câble, BlueCaster attribue un câble dès que Windows en liste un.
- **Périphériques audio** et l'assistant de configuration suggèrent les câbles manquants (voir [Câbles virtuels](#virtual-cables)).
- Un appareil ajouté dans **Périphériques audio** démarre de la même façon.

Quel câble transporte quoi :

| Câbles installés | Le son vient de | Le micro joue dans |
|:-----------------|:-----------------|:----------------------|
| Les deux | Le Hi-Fi Cable | VB-CABLE |
| Un seul | Un périphérique de sortie sous **Sorties audio** : l'audio d'un écran ou d'un téléviseur s'il y en a un (la sortie par défaut de Windows s'il y en a plusieurs), sinon la sortie par défaut de Windows | Ce câble |
| Aucun, avec l'audio d'un écran ou d'un téléviseur et une carte son | L'écran ou le téléviseur | La carte son, micro réglé sur **Désactivé** |

- En mode développeur, vous pouvez régler le micro sur **Activé** pour qu'une application qui enregistre un périphérique de sortie (la capture de sortie audio d'OBS) puisse récupérer le micro à cet endroit. **Auto** ne peut pas savoir qui écoute une carte son.
- Quand vous installez un câble plus tard, BlueCaster configure de nouveau deux types d'appareils, comme le ferait l'assistant : ceux qu'il a configurés automatiquement, et ceux sur **Sortie par défaut de Windows** qui ont un tel micro.
- Une source de sortie ou un micro que vous avez choisis vous-même restent tels quels.
- Un appareil sur **Sortie par défaut de Windows** dont le micro joue dans le câble qui est la sortie par défaut de Windows passe lui aussi sur cette source de son. Sinon, le micro s'entendrait dans le casque.

Ce que propose la liste :

- La liste ne contient que les câbles depuis lesquels les applications peuvent enregistrer.
- La liste exclut le câble que BlueCaster capture lui-même : la **Source de sortie**, ou la sortie par défaut de Windows avec **Sortie par défaut de Windows**. Elle n'exclut pas la source de sortie d'un autre appareil devenue sortie par défaut pendant que cet appareil est connecté.
- La liste exclut aussi l'autre côté de ce câble, car le micro serait mixé avec la lecture. Par exemple, *CABLE In 16ch* de VB-CABLE enregistre dans le même *CABLE Output* que *CABLE Input*.
- De même, tant que **Source d'entrée** n'est pas sur **Désactivé**, la liste **Source de sortie** exclut le câble dans lequel joue le micro.
- *CABLE Input* et *CABLE Output* sont les deux extrémités d'un même câble. Pour une source de sortie virtuelle et le micro à la fois, il faut donc deux câbles. La paire recommandée est le Hi-Fi Cable pour le son et VB-CABLE pour le micro (voir [Câbles virtuels](#virtual-cables)).
- Avec **Développeur > Réglages de l'app > Afficher tous les appareils audio dans les listes de sources** activé, les deux listes proposent tous les périphériques :
  - Les sorties sans côté enregistrement (haut-parleurs, etc.) apparaissent sous **Écoute de contrôle**, puisqu'elles ne font que jouer le micro.
  - Le câble 16 canaux de VB-CABLE apparaît sous le nom *CABLE Output · CABLE In 16ch* : le côté enregistrement qu'il partage, puis son propre nom.
  - Le câble de la source de sortie apparaît grisé, suivi de *(utilisée comme source de sortie)*.

Avertissements sous **Source d'entrée** :

- Si le micro joue dans le Hi-Fi Cable et que les côtés lecture et enregistrement du câble tournent à des fréquences d'échantillonnage différentes dans les paramètres de son de Windows, un avertissement s'affiche. Si les applications n'entendent rien, réglez les deux sur la même fréquence.
- Le périphérique du micro ne doit pas non plus être la sortie par défaut de Windows. Les applications entendraient la lecture mélangée au micro, et une source de sortie située sur un autre périphérique ne recevrait rien. Un avertissement vous le signale.

#### Égaliseur {#equalizer}

**Égaliseur**, sur chaque appareil, façonne le son envoyé à l'appareil avec jusqu'à 16 points. Cliquez sur la ligne pour l'ouvrir.

- L'égaliseur est désactivé par défaut. Tant qu'il est désactivé, l'audio est envoyé tel qu'il est capturé, et le graphique et ses commandes sont grisés.
- Un nouvel égaliseur démarre avec dix points aux fréquences standard d'un égaliseur 10 bandes (31 Hz à 16 kHz). Les dix points sont à plat : le son reste identique tant que vous n'en déplacez aucun.
- Une fois l'égaliseur activé, le graphique montre la courbe de 20 Hz à 20 kHz :

| Action | Comment |
|:-------|:----|
| Ajouter un point | Double-cliquez sur le graphique, ou cliquez sur **Ajouter un point** |
| Déplacer un point | Faites-le glisser : gauche/droite change la fréquence, haut/bas le gain (±12 dB) |
| Changer sa largeur (Q) | Tournez la molette de la souris au-dessus du point |
| Changer son type ou le supprimer | Cliquez dessus avec le bouton droit : **Cloche**, **Plateau grave**, **Plateau aigu**, **Coupe-bas**, **Coupe-haut** |
| Saisir des valeurs exactes | Cliquez sur un point, ou choisissez son numéro sous **Point**, puis utilisez les champs sous le graphique (type, fréquence, gain, Q) |
| Utiliser le clavier | Atteignez un point avec Tab ; les touches fléchées le déplacent (Maj : pas plus grands), Page préc. / Page suiv. changent le Q, Suppr le supprime |
| Revenir aux dix points à plat | **Réinitialiser** |
| Enregistrer les points dans un fichier | **Exporter** : un fichier texte au format Equalizer APO, qu'utilisent aussi AutoEq et beaucoup d'autres applications d'égalisation |

- Les changements s'appliquent pendant la diffusion, sans reconnexion.
- Un point que vous faites glisser s'entend pendant le déplacement et est enregistré quand vous le relâchez.
- Pour éviter que les hausses ne saturent, BlueCaster baisse le niveau de la plus forte hausse de la courbe, et un limiteur garde les crêtes sous la pleine échelle. Monter une bande rend donc le reste plus faible, plutôt que cette bande plus forte.
- Le réglage est conservé par appareil, pour les appareils classiques comme pour les appareils LE Audio.

#### Tous les appareils audio {#all-audio-devices}

**Tous les appareils audio**, au-dessus de la liste, regroupe les interrupteurs qui s'appliquent à tous les appareils :

- **Synchro du volume Windows** (voir [Volume](#volume))
- **Contrôler la lecture avec les boutons de l'appareil audio** (voir [Boutons du casque](#headphone-buttons))
- **Reconnecter automatiquement** (voir [Délais de connexion dépassés](#connection-timeouts))

La **Taille max. des paquets média** de chaque appareil se trouve sur l'écran **Développeur** (voir [Taille max. des paquets média](#max-packet)).

### Diagnostic

Diagnostic montre comment se comporte la liaison et rassemble ce dont un rapport de bogue a besoin.

#### Onglets et outils {#diagnostics-tabs}

- **Qualité de liaison** pendant la diffusion : débit réel, paquets, paquets abandonnés avant envoi, audio perdu à la capture, file d'envoi, délai signalé par l'appareil (voir [Latence](#latency)), temps radio utilisé, signal (RSSI) et canaux AFH (voir [Qualité de liaison et AFH](#link-quality)).
  - Tant que le micro du casque est ouvert, la liaison d'appel d'un appareil classique est mesurée de la même façon : son codec (p. ex. mSBC) et ce qu'elle envoie.
  - Une carte **Micro** montre alors les paquets qui reviennent : reçus, abîmés en transmission et masqués.
- **Radio** : les 79 canaux Bluetooth de la bande 2,4 GHz, avec ceux que la liaison utilise et ceux que l'adaptateur évite.
  - Les canaux Wi-Fi figurent en dessous, avec quelques conseils pour une liaison plus propre.
  - En mode développeur, **Analyser** ajoute les réseaux Wi-Fi 2,4 GHz à proximité (voir [L'onglet Radio](#radio-tab)).
- **Détails du codec** pendant la diffusion : la charge utile média, les en-têtes, la trame du codec et le nombre de trames par paquet. À côté de ce qui est utilisé figure ce qu'annonce le point de terminaison de l'appareil :
  - SBC : le bitpool, les fréquences d'échantillonnage, les modes de canal, les blocs, les sous-bandes et l'allocation des bits
  - AAC : les types d'objet, les fréquences d'échantillonnage, les canaux, le débit maximal et le VBR
  - les autres codecs : les fréquences d'échantillonnage, les profondeurs de bits et le débit maximal
- **Micro** : teste le micro du casque d'un appareil Bluetooth classique pendant la diffusion. Les appareils LE Audio ne sont pas encore pris en charge.
  1. **Enregistrer** ouvre le micro et enregistre jusqu'à 10 secondes, en affichant le niveau sur la barre. Pendant ce temps, l'appareil joue en qualité d'appel. Si le micro n'a encore jamais été ouvert sur cette connexion, l'appareil se reconnecte d'abord.
  2. **Écouter** lit l'enregistrement dans le casque.

  Quitter l'onglet met fin au test, et la lecture revient au codec de l'appareil.
- **Déroulement de la connexion** : les onze étapes de la dernière tentative de connexion, chacune marquée OK, Avertissement ou Échec, avec sa durée. **Copier le déroulement** copie ces étapes.
  - Les étapes : démarrage, adaptateur Bluetooth, connexion ACL / AVDTP, découverte des capacités, sélection du codec, capture audio, configuration du flux, encodeur, démarrage du flux, envoi audio, et maintien de la connexion avec déconnexions / reconnexions.
- **Journal** : le journal en direct.
  - Filtrez-le par niveau (tous les niveaux, info et plus, avertissements et erreurs, erreurs uniquement), par texte et sur la tentative de connexion en cours (**Tentative actuelle uniquement**).
  - **Copier le journal affiché** copie ce qui est affiché.
  - **Ouvrir le dossier des journaux** ouvre le dossier des fichiers journaux. Contrairement à **Copier le diagnostic**, ces fichiers ne sont pas masqués : ils contiennent les adresses Bluetooth et votre nom d'utilisateur Windows.
- **Démarrer la capture HCI** / **Arrêter la capture HCI** (voir [Vérifier le flux média](#verify-stream)).
- **Copier le diagnostic** : copie un résumé dans le presse-papiers, prêt à être collé dans un rapport de bogue. Le résumé contient la version, le système, l'adaptateur, l'appareil audio (codec, ses réglages et son ordre), le déroulement, les avertissements / erreurs et le journal récent.
  - **Masquer les adresses Bluetooth** (activé par défaut) remplace les adresses par `<addr-1>`, `<addr-2>`... (celle de l'adaptateur par `<adapter>`) et les noms d'appareils par `<device-1>`, `<device-2>`....
  - Le masquage cache aussi les numéros de série USB, les chemins de fichiers au-dessus du dossier de l'application (`<path>\BlueCaster\logs\...`) et votre compte Windows (nom d'utilisateur et SID).
  - Le même masquage s'applique au rapport de plantage et aux textes d'erreur copiés pour un rapport de bogue.

#### Signaler un problème {#report-a-problem}

1. Sous **Journalisation détaillée**, choisissez **Détaillée (debug)** ou **Tout (trace, 1 heure)**. Les deux niveaux enregistrent bien davantage d'informations sur le Bluetooth, l'USB, la capture audio et l'encodage.
2. Reproduisez le problème.
3. Sous **Paquet de diagnostic**, cliquez sur **Enregistrer…**. Choisissez d'inclure ou non les captures HCI, et de masquer ou non les adresses Bluetooth dans les fichiers texte. BlueCaster enregistre un seul `.zip`.
4. Cliquez sur **Signaler sur GitHub** pour ouvrir un nouveau rapport de bogue prérempli avec la version, le build de Windows, l'adaptateur, le casque, le codec, le mode de capture et les informations de diagnostic (adresses masquées). L'Explorateur affiche le paquet, pour que vous puissiez le glisser dans le rapport.

- Le niveau debug reste actif 24 heures, même après un redémarrage (utile pour les problèmes au démarrage), puis se désactive automatiquement.
- Les paquets sont enregistrés dans `logs\bundles\` du dossier des paramètres. Les 3 plus récents sont conservés.
- Un paquet contient :
  - les informations de diagnostic
  - les fichiers journaux du cœur, de la fenêtre et de l'assistant de pilote
  - les rapports de plantage
  - les informations système : adaptateurs Bluetooth USB et leurs pilotes, appareils associés à Windows, périphériques audio
  - les paramètres et les réglages de codec de chaque appareil (jamais les clés de liaison)
  - l'enregistreur HCI permanent
- Dans la mesure du possible, BlueCaster garde le paquet sous la limite de 25 Mo des pièces jointes GitHub : journaux les plus récents en premier, jusqu'à 48 Mo de texte, les 5 enregistrements et les 2 minidumps les plus récents.

{: .note }
Laissez les captures HCI désactivées, sauf si on vous les a demandées. Les captures HCI conservent les adresses Bluetooth et les noms d'appareils, mais pas les clés d'association.

#### Toujours enregistré {#always-recorded}

BlueCaster enregistre aussi certaines données en permanence, pour qu'un problème survenu une seule fois puisse quand même être analysé :

- **Enregistreur HCI permanent** : les dernières minutes de trafic Bluetooth sont gardées en mémoire, avec les charges utiles média tronquées et les clés d'association retirées. Elles sont enregistrées dans `logs\hci\` chaque fois qu'un flux échoue ou qu'une connexion est perdue. Chaque fichier fait au plus quelques Mo, et les 10 fichiers les plus récents sont conservés.
- **Rapports de plantage** : si BlueCaster plante, un minidump `.dmp` et un fichier `.txt` sont écrits dans `logs\crash\`. Les 5 plus récents par programme sont conservés.

L'espace disque utilisé reste limité :

- Le journal d'une journée normale fait bien moins de 1 Mo, et 7 jours sont conservés.
- Avec la journalisation détaillée, le fichier d'une journée contient au plus 100 Mo de lignes debug et trace. Au-delà, seuls les niveaux info et plus sont écrits jusqu'au lendemain.

### Développeur {#developer}

Cet écran s'affiche tant que **Paramètres > Mode développeur** est activé. Développeur sert à tester des appareils et à résoudre des problèmes ; la plupart des utilisateurs n'en ont jamais besoin. Certains de ses réglages ne fonctionnent qu'avec certains appareils. L'écran a sept onglets.

#### Réglages de l'app {#developer-app-settings}

| Réglage | Rôle | Par défaut |
|:--------|:-------------|:--------|
| **Utiliser le mélangeur de volume** | Active l'écran **Mélangeur de volume**, la liste des applications du volet et la coupure de la sortie (voir [Mélangeur de volume et coupure de la sortie](#volume-mixer)). Déconseillé : VB-CABLE est un meilleur moyen de garder le PC silencieux | Désactivé |
| **Afficher tous les appareils audio dans les listes de sources** | **Source de sortie** et **Source d'entrée** dans **Périphériques audio** proposent tous les périphériques, y compris ceux qui ne conviennent pas (voir [Câbles pour le micro](#microphone-cables)) | Désactivé |
| **Masquer l'avertissement sur les périphériques audio virtuels** | Retire l'avertissement signalant qu'un câble de VB-Audio manque (voir [Câbles virtuels](#virtual-cables)) | Désactivé |
| **Inclure les versions alpha dans les mises à jour** | Propose aussi les versions alpha (voir [Mises à jour](#updates)) | Activé dans les versions alpha |

#### Réglages des codecs {#developer-codec-settings}

- Des interrupteurs pour comprendre pourquoi un appareil reste muet : bit marqueur RTP, journalisation des premiers paquets média, configuration AAC et options de l'encodeur.
- La **Taille max. des paquets média** de chaque appareil enregistré (voir [Taille max. des paquets média](#max-packet)).
- **Utiliser les réglages de chaque codec quand il est choisi automatiquement** : avec la sélection automatique activée, le **…** d'une carte de codec s'ouvre sans désactiver la sélection automatique. Le codec choisi automatiquement se connecte alors avec ces réglages au lieu de ceux d'Auto.
- **Adapter la fréquence et la profondeur de bits à la sortie du PC** : une fréquence d'échantillonnage ou une profondeur de bits réglée sur Auto suit le format du périphérique de sortie dans les paramètres de son de Windows, au lieu de 48 kHz.
  - Parmi les fréquences que l'appareil annonce pour le codec, BlueCaster prend celle du PC, sinon la plus proche de la même famille (multiples de 44,1 ou de 48 kHz), sinon la plus proche au-dessus.
  - Une sortie 16 bits diffuse en 16 bits.
- **Ignorer le débit maximal de l'appareil** : chaque codec fonctionne au débit de la qualité choisie, même si l'appareil annonce un maximum plus bas (le débit de LHDC V5, d'AAC ou d'Opus 05, ou le bitpool SBC).
  - L'écran **Codecs** propose alors toutes les qualités et tous les bitpools.
  - Au-delà de son maximum, un appareil peut décrocher ou devenir muet.
- **ABR plus rapide, avec des débits plus élevés** : avec l'ABR activé, LHDC V5 monte au-delà de 400 kbps, jusqu'à 1000 kbps ou jusqu'au maximum de l'appareil.
  - Au-delà de 400 kbps, LHDC V5 redescend d'un niveau à la fois quand la connexion faiblit.
  - LDAC augmente la qualité d'un niveau par seconde, au lieu de toutes les 2 à 6 secondes.
  - Sur une connexion faible, attendez-vous à plus de coupures.
- **Limite de la file d'envoi** : la durée pendant laquelle un paquet média peut attendre dans la file d'envoi avant d'être abandonné, de 50 à 2000 ms (vide = 350 ms). Cette limite ne réduit pas le délai sur une bonne liaison (voir [Latence](#latency)).
- **Encoder à l'envoi** : quand la liaison est bloquée, l'audio attend non encodé, et non sous forme de paquets déjà encodés.
  - Avec l'ABR activé (SBC, SBC XQ, LDAC, LHDC V5 et aptX Adaptive), l'audio part alors au débit auquel l'ABR est descendu entre-temps, et non à celui du début du blocage.
  - Le blocage lui-même n'est pas raccourci : rien ne part avant que la radio reprenne. Seul le rattrapage qui suit demande moins de données.
  - L'audio qui attend plus longtemps que la limite de la file d'envoi est abandonné dans les deux cas. Diagnostic compte l'audio en attente dans l'attente de la file d'envoi.

Tous ces réglages sont désactivés par défaut et s'appliquent au démarrage du flux suivant. Tant que l'un d'eux est activé, un bandeau le signale. **Tout désactiver** les réinitialise.

#### Fabricants {#developer-vendors}

Fabricants indique si BlueCaster utilise les protocoles propres des écouteurs : Huawei pour LDAC, OPPO pour le Hi-Res, AirPods pour la batterie et le contrôle du bruit (voir [Codecs](#codecs)).

- Chaque fabricant a un **Protocole du fabricant** :
  - **Automatique** (par défaut) : les écouteurs qui s'identifient comme des appareils de ce fabricant, quel que soit leur nom
  - **Toujours** : n'importe quel appareil
  - **Jamais**
- OPPO propose aussi **Demander Hi-Res à chaque connexion (reconnexion à chaque fois)**.
- Les modifications s'appliquent au démarrage du flux suivant. Tant que l'un de ces réglages est modifié, un bandeau le signale, et **Tout désactiver** les réinitialise.
- Ces réglages ne sont pas utilisés tant que le mode développeur est désactivé.

#### Journalisation {#developer-logging}

- La durée de conservation des fichiers journaux (7 jours par défaut).
- La limite de taille quotidienne (100 Mo par défaut).
- Une journalisation détaillée permanente : sans limite de 24 heures ou d'1 heure, et active dès le démarrage du cœur.
- La ligne d'état du flux, toutes les 10 secondes.
- **Ajouter un marqueur** : écrit une ligne numérotée dans le journal, pour retrouver ce moment plus tard.

Désactiver le mode développeur rétablit les valeurs par défaut.

#### Test avec récepteur pair {#developer-receiver}

Diffuse vers le récepteur de mesure sur un autre PC et compare ce qui a été envoyé avec ce qui est arrivé (voir [Test avec récepteur pair](#receiver)).

#### Puce {#developer-chip}

- Exécute un script de puce sur un adaptateur sous WinUSB : des requêtes à la puce, saisies ou chargées depuis un fichier.
- L'onglet s'adresse à ceux qui ajoutent la prise en charge d'une puce (voir [Ajouter la prise en charge d'une puce](chip-support#chip-scripts)).
- Les lignes susceptibles de modifier la puce ne s'exécutent qu'après un clic sur **Les exécuter**.
- Le Bluetooth s'arrête pour cela et redémarre à la prochaine utilisation.

#### Débogage {#developer-debug}

Des expériences, toutes désactivées par défaut. Sous **Clés d'association et Windows** :

- **Copier aussi les clés LE dans Windows lors de la restauration du pilote d'origine** : lors de **Restaurer le pilote d'origine**, écrit les clés LE de BlueCaster (Long Term Key, EDIV, Rand, taille de clé, Identity Resolving Key) dans Windows.
  - Cela ne concerne que les appareils dont Windows garde déjà des clés LE pour cet adaptateur.
  - Les anciennes clés de Windows sont sauvegardées dans `pairing\replaced_windows_keys.json`, lisible uniquement par votre utilisateur Windows.
- **Comparer avec Windows** (autorisation de l'administrateur) : compte, pour un adaptateur, les appareils dont les clés de liaison et les clés LE sont identiques dans BlueCaster et dans Windows, différentes, ou présentes d'un seul côté.
  - Le résultat n'affiche et ne journalise que des nombres, jamais une adresse ni une clé : il peut donc être partagé sans risque.
  - Le résultat liste aussi les noms, types et tailles des valeurs que Windows garde pour l'adaptateur et ses appareils LE, jamais leur contenu.

### Adaptateur

Adaptateur affiche vos adaptateurs Bluetooth USB et configure leur pilote et leur firmware.

#### Liste des adaptateurs {#adapter-list}

- Les adaptateurs Bluetooth USB détectés, avec leur puce, leur adresse, leur ID USB, leur version Bluetooth, leur **Pilote** et leur **Firmware**.
- La liste se met à jour automatiquement quand vous branchez ou débranchez un adaptateur.
- **Pilote** est **Pilote d'origine** (celui installé par Windows ou le fabricant ; survolez-le pour voir son nom) ou **Pilote WinUSB** (celui qu'utilise BlueCaster).
- Un adaptateur Realtek affiche son adresse, tirée de son numéro de série USB, avant même d'avoir été utilisé.
- Pour les autres adaptateurs, l'adresse et la version Bluetooth apparaissent une fois que le Bluetooth de Windows ou BlueCaster a utilisé l'adaptateur. Survolez la ligne pour savoir pourquoi.
- Pendant le démarrage d'un adaptateur dont BlueCaster charge lui-même le firmware (Intel, MediaTek, Qualcomm), l'écran affiche la progression du chargement et signale un éventuel échec.

#### Pilote et firmware {#adapter-driver-firmware}

- **Remplacer par le pilote WinUSB** / **Restaurer le pilote d'origine** (voir [Installation](setup#winusb)). Windows demande chaque fois l'autorisation de l'administrateur, comme pour tout bouton marqué d'un bouclier.
- La restauration transmet aussi à Windows les associations plus récentes de BlueCaster, pour les appareils que Windows avait associés via cet adaptateur. Ces appareils se connectent alors dans Windows sans nouvelle association.
- **Puce Bluetooth** sert au firmware, avec **Télécharger le firmware**, **Ouvrir la page de téléchargement** et **Ouvrir le dossier du firmware** (voir [Firmware](setup#firmware)).
- Un adaptateur d'un autre fabricant indique à la place l'origine de son firmware, comme **Du pilote de MediaTek**, **Du dossier du firmware** ou **Inutile**. Il affiche **Chargé** une fois que BlueCaster a chargé le firmware.
- Un adaptateur Realtek dont le firmware vient du pilote Windows de Realtek affiche à la place **Utiliser un firmware personnalisé**. **Utiliser le firmware du pilote** permet de revenir en arrière.

{: .note }
**Limitation :** la restauration ne transmet pas les clés LE à Windows. Un appareil que Windows utilise en LE (LE Audio) doit être associé de nouveau dans Windows. Le mode développeur permet d'essayer : **Développeur > Débogage**.

#### Adaptateurs que BlueCaster ne peut pas utiliser {#unsupported-adapters}

- Un adaptateur que BlueCaster ne peut pas utiliser (certains modèles MediaTek et Qualcomm) garde son pilote. Ses boutons WinUSB et firmware sont désactivés.
- En mode développeur, vous pouvez quand même lui attribuer WinUSB.
- **Lire les infos de la puce**, sur un adaptateur sous WinUSB, enregistre dans `logs\probe\` les réponses de la puce à quelques commandes de lecture, pour ceux qui voudraient en ajouter la prise en charge. Le Bluetooth s'arrête pour cela et redémarre à la prochaine utilisation.
- **Signaler sur GitHub** ouvre ensuite une issue préremplie avec ces informations.

#### Bluetooth et Wi-Fi {#adapter-bluetooth-wifi}

- **Éviter les canaux Wi-Fi** : Auto, Désactivé ou Manuel (voir [Qualité de liaison et AFH](#link-quality)). À côté figurent les canaux Wi-Fi :
  - Auto : ceux qu'Auto évite actuellement (lecture seule)
  - Désactivé : aucun (lecture seule)
  - Manuel : ceux que vous saisissez
- **Pile Bluetooth** : arrêtée (elle démarre à la première recherche ou connexion), en démarrage, prête ou en erreur, et **Redémarrer le Bluetooth**.

#### Deux adaptateurs {#two-adapters}

- **Utiliser cet adaptateur** apparaît sur la carte de chaque adaptateur dès que deux adaptateurs ont WinUSB. BlueCaster ouvre alors cet adaptateur au lieu du premier trouvé.
- Le Bluetooth redémarre sur l'adaptateur choisi, et un flux se reconnecte.
- **Choisir automatiquement**, sur la carte de l'adaptateur choisi, revient au premier trouvé.
- L'adaptateur utilisé est marqué **Utilisé** et nommé à côté de **Pile Bluetooth**.
- Un adaptateur choisi mais pas encore utilisé est marqué **Choisi**. Le Bluetooth ouvre cet adaptateur au prochain démarrage, ou un autre programme l'occupe.

### Paramètres

| Section | Paramètres |
|:--------|:---------|
| Apparence | Langue, thème (Système / Clair / Sombre) |
| Démarrage | **Démarrer avec Windows** et **Démarrer dans la zone de notification** (voir [Démarrer avec Windows](#autostart)), **Réduire dans la zone de notification** et **Ouvrir la petite fenêtre depuis** (voir [Zone de notification et volet](#tray)) |
| Notifications | **Notifier lorsqu'un appareil se connecte** : l'appareil, sa batterie, le codec et ses paramètres ; activé par défaut |
| | **Prévenir quand la batterie est faible** : **Sous 20%** (par défaut), **Sous 10%**, **Sous 5%** ou **Jamais**. Une fois par connexion, et de nouveau seulement une fois la batterie remontée de 5 points au-dessus du seuil |
| Mises à jour | **Rechercher des mises à jour**, **Rechercher les mises à jour au démarrage**, **Inclure les préversions dans les mises à jour** (propose aussi les versions bêta), **Mettre à jour maintenant** (voir [Mises à jour](#updates)) |
| Avancé | **Mode développeur** (voir ci-dessous), **Dossier des paramètres** avec **Ouvrir le dossier des paramètres**, **Lancer la configuration** |

Le **Mode développeur** s'applique sans redémarrage. Il ajoute :

- l'écran [Développeur](#developer)
- la **Structure des trames** SBC dans les réglages du codec
- les clés d'association de l'étiquette **Services** dans **Périphériques audio** (voir [Services et clés d'association](#shared-pairing))
- le codec **Opus (PipeWire)**
- **Lire les infos de la puce** dans **Adaptateur**
- plus de détails dans le journal

**Quitter BlueCaster** se trouve en bas.

L'écran **À propos** affiche :

- la version et la licence de BlueCaster
- sous **Logiciels tiers** : les bibliothèques, les **Licences tierces**, une mention indiquant que les câbles de VB-Audio sont des donationwares de VB-Audio, et la fenêtre des câbles (**Périphériques audio virtuels**)

### Configuration au premier lancement

L'**Assistant de configuration** s'ouvre au premier démarrage, quand il n'y a encore aucun appareil audio ou aucun adaptateur avec WinUSB. L'assistant s'ouvre à chaque démarrage jusqu'à ce que vous l'ayez terminé ou ignoré une fois. **Paramètres > Lancer la configuration** le rouvre. Voir [Installation](setup#first-run).

1. Choisissez l'adaptateur, le pilote et le firmware. Les appareils que Windows a associés via l'adaptateur sont indiqués en premier, car ils cesseront de fonctionner avec Windows.
2. Cherchez vos appareils audio.
   - **Connecter** enregistre un appareil avec les meilleurs réglages pour lui et le connecte.
   - Pour un appareil associé dans Windows, BlueCaster vous demande d'abord confirmation.
   - **Importer les associations de Windows** liste les appareils que Windows a associés via cet adaptateur (voir [Services et clés d'association](#shared-pairing)).
   - **Suivant** fonctionne aussi sans appareil. Vous pourrez en ajouter un plus tard dans **Périphériques audio**.
3. Réglez les **Paramètres généraux** : thème, **Démarrer avec Windows** et **Démarrer dans la zone de notification** (une première configuration active les deux), notifications et **Rechercher les mises à jour au démarrage**.

## Zone de notification et volet {#tray}

BlueCaster continue de s'exécuter dans la zone de notification, avec ou sans la fenêtre.

- **Clic gauche** sur l'icône pour ouvrir le volet.
  - Le volet affiche l'appareil et son état, **Connecter** / **Déconnecter**, le volume, le sélecteur d'appareil, le codec (une liste pour le choisir, comme dans l'Accueil), la qualité de liaison et **Ouvrir BlueCaster**.
  - Le volet n'est pas plus haut que son contenu. Appuyez sur Échap ou cliquez ailleurs pour le masquer.
  - Si une erreur nécessite un écran de la fenêtre principale (Codecs, Périphériques audio, l'adaptateur), son bouton ouvre la fenêtre sur cet écran.
- **Clic droit** pour le menu. Le menu s'ouvre immédiatement, sans lancer la fenêtre. Il contient :
  - **Ouvrir BlueCaster**
  - les 10 premiers appareils par ordre de nom : une entrée LE Audio porte la mention « (LE Audio) », et l'appareil qui diffuse est coché. Cliquez sur un appareil pour le connecter.
  - les modes de **Contrôle du bruit** pendant la diffusion vers des AirPods, avec le mode actuel coché
  - **Déconnecter** et **Quitter**
- L'info-bulle indique si BlueCaster est inactif ou connecté.

### Où s'ouvre le volet {#flyout-position}

**Paramètres > Ouvrir la petite fenêtre depuis** définit où s'ouvre le volet. Par défaut : **Icône de la zone de notification**.

| Choix | L'icône de la zone de notification ouvre | Le volet |
|:-------|:--------------------|:-----------|
| **Icône de la zone de notification** | Le volet | S'ouvre depuis l'icône de la zone de notification |
| **Paramètres rapides (bouton de volume)** (Windows 11) | La fenêtre principale | S'ouvre avec les Paramètres rapides, par-dessus leurs panneaux, et se ferme avec eux. Vous pouvez y utiliser le volet sans fermer les panneaux. Si l'écran n'est pas assez haut, le volet s'ouvre à leur gauche |
| **Nulle part** | La fenêtre principale | Ne s'ouvre pas |

### Réduire et fermer {#tray-minimize}

- Avec **Paramètres > Réduire dans la zone de notification** activé (par défaut), réduire ou fermer la fenêtre ne fait que la masquer dans la zone de notification. La diffusion continue.
- Si ce réglage est désactivé, la fenêtre se réduit dans la barre des tâches, et la fermer quitte BlueCaster.
- **Quitter** dans le menu de la zone de notification, ou **Paramètres > Quitter BlueCaster**, arrête la diffusion, libère l'adaptateur et ferme complètement BlueCaster.

## Démarrer avec Windows {#autostart}

**Paramètres > Démarrer avec Windows** lance BlueCaster à l'ouverture de votre session.

- Avec **Démarrer dans la zone de notification** activé, BlueCaster démarre en arrière-plan : seule l'icône de la zone de notification apparaît, et vous ouvrez la fenêtre depuis cette icône.
- Avec **Démarrer dans la zone de notification** désactivé (par défaut), la fenêtre principale s'ouvre.
- L'installation de la v2 par-dessus la v1 active **Démarrer dans la zone de notification**, car la v1 démarrait toujours dans la zone de notification.

<details markdown="1">
<summary>Où le réglage est enregistré</summary>

- Le réglage est la valeur `BlueCaster` sous `HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Run`.
- Sa donnée est `"<folder>\bluecaster-core.exe"`, suivie de `--background` lorsque **Démarrer dans la zone de notification** est activé.
- Pour désactiver le réglage à la main, supprimez cette valeur.

</details>

## Dossier des paramètres {#settings-folder}

BlueCaster enregistre ses paramètres, les appareils enregistrés, les associations et les journaux dans `%AppData%\BlueCaster` (**Paramètres > Ouvrir le dossier des paramètres**). Pour utiliser un autre dossier, par exemple un dossier partagé par plusieurs installations de Windows sur le même PC, définissez la variable d'environnement `BLUECASTER_CONFIG_DIR` sur ce dossier :

1. Quittez BlueCaster (**Paramètres > Quitter BlueCaster**).
2. Pour conserver vos paramètres actuels, copiez tout le contenu de `%AppData%\BlueCaster` dans le nouveau dossier.
3. Ouvrez **Modifier les variables d'environnement pour votre compte** depuis le menu Démarrer. Ajoutez une variable nommée `BLUECASTER_CONFIG_DIR` avec le dossier comme valeur, par exemple `D:\BlueCaster`.
4. Déconnectez-vous, reconnectez-vous, puis lancez BlueCaster.

- Les lettres de lecteur peuvent changer d'une installation à l'autre. Dans chaque installation, saisissez le chemin tel que cette installation le voit.
- Les installations qui utilisent le même adaptateur Bluetooth partagent aussi les associations : un casque associé dans une installation se connecte dans les autres sans nouvelle association.

{: .warning }
N'exécutez pas BlueCaster dans deux installations avec le même dossier en même temps.

## Mode CLI

`bluecaster-core.exe --cli` diffuse depuis une console, avec le même cœur que la fenêtre.

- Quittez d'abord BlueCaster (zone de notification > **Quitter**), car un seul programme à la fois peut utiliser l'adaptateur.
- La CLI ne lit pas les réglages des appareils enregistrés. Vous passez tout en options.

### Utilisation de base

```bash
# Choisir automatiquement le meilleur codec
bluecaster-core.exe --cli -d AA:BB:CC:DD:EE:FF
```

- Ctrl+C arrête la diffusion.
- La CLI affiche l'état, le codec et le débit, et à la fin le nombre de paquets envoyés et abandonnés.

### Choix du codec

```bash
bluecaster-core.exe --cli -d AA:BB:CC:DD:EE:FF -c ldac      # LDAC
bluecaster-core.exe --cli -d AA:BB:CC:DD:EE:FF -c aptxhd    # aptX HD
bluecaster-core.exe --cli -d AA:BB:CC:DD:EE:FF -c aptxll    # aptX Low Latency
bluecaster-core.exe --cli -d AA:BB:CC:DD:EE:FF -c aptx      # aptX
bluecaster-core.exe --cli -d AA:BB:CC:DD:EE:FF -c aac       # AAC
bluecaster-core.exe --cli -d AA:BB:CC:DD:EE:FF -c sbc       # SBC
bluecaster-core.exe --cli -d AA:BB:CC:DD:EE:FF -c lhdcv5    # LHDC V5
bluecaster-core.exe --cli -d AA:BB:CC:DD:EE:FF -c opus      # Opus (48 kHz, 256 kbps)
bluecaster-core.exe --cli -d AA:BB:CC:DD:EE:FF -c opus05    # Opus 05 de PipeWire (vers des récepteurs PipeWire)
bluecaster-core.exe --cli -d AA:BB:CC:DD:EE:FF -c aptxad    # aptX Adaptive (48 kHz ; --rate 96000 pour 96 kHz)
```

**Priorité du choix automatique :** LHDC V5 > LDAC > aptX Adaptive > Opus > aptX HD > aptX > aptX LL > AAC > SBC XQ > SBC. FastStream et Opus 05 ne servent que s'ils sont choisis.

Si le casque ne propose pas le codec demandé, la CLI s'arrête avec une erreur qui en explique la raison. Pour l'éviter :

- Utilisez `-c auto` (par défaut) pour prendre le meilleur codec que propose le casque.
- Ou ajoutez `--fallback` pour vous replier sur le meilleur codec proposé au lieu de celui demandé, comme le fait l'application (voir [Famille aptX et aptX Adaptive](#aptx-compatibility)).

### Qualité

```bash
bluecaster-core.exe --cli -d AA:BB:CC:DD:EE:FF -c ldac -q hq   # Haute, 990 kbps (par défaut)
bluecaster-core.exe --cli -d AA:BB:CC:DD:EE:FF -c ldac -q sq   # Moyenne, 660 kbps
bluecaster-core.exe --cli -d AA:BB:CC:DD:EE:FF -c ldac -q mq   # Basse, 330 kbps

# LHDC V5 : hq 1000 / mhq 900 / sq 500 / mq 400 kbps
bluecaster-core.exe --cli -d AA:BB:CC:DD:EE:FF -c lhdcv5 -q sq   # Moyenne, 500 kbps

# aptX Adaptive : hq 427 / ll 265 kbps
bluecaster-core.exe --cli -d AA:BB:CC:DD:EE:FF -c aptxad -q ll   # Faible latence
```

- Les autres codecs n'ont pas de réglage de qualité. Ils fonctionnent en `hq`, au débit le plus élevé que le casque accepte.
- Pour aptX, aptX HD, aptX LL et FastStream, le débit est fixé par le codec.
- Un niveau qu'un codec n'a pas fonctionne en `hq` : `mhq` pour tout codec autre que LHDC V5, `sq` / `mq` pour aptX Adaptive, `ll` pour tout codec autre qu'aptX Adaptive.

### ABR (débit adaptatif) {#abr}

L'ABR baisse automatiquement le débit quand la connexion Bluetooth est instable, et le remonte quand les conditions s'améliorent. Dans la fenêtre, l'ABR se trouve dans les réglages d'un codec (**...** sur sa carte dans **Codecs**).

```bash
bluecaster-core.exe --cli -d AA:BB:CC:DD:EE:FF -c ldac -a
bluecaster-core.exe --cli -d AA:BB:CC:DD:EE:FF -c lhdcv5 -a
bluecaster-core.exe --cli -d AA:BB:CC:DD:EE:FF -c aptxad -a
```

| Codec | Ce que fait l'ABR |
|:------|:--------------|
| LDAC | Passe d'un mode de qualité à l'autre |
| LHDC V5 | Reste entre 160 et 400 kbps. Descend au palier le plus bas dès que la connexion faiblit, puis remonte d'un palier toutes les 5 s |
| aptX Adaptive | Passe d'un niveau à l'autre en Haute (voir [aptX Adaptive](#aptx-adaptive)) |
| SBC, SBC XQ | Baisse le bitpool de 2, et le remonte de 1 chaque seconde |

Avec SBC, SBC XQ, LHDC V5 et aptX Adaptive, un appareil qui tient un cran plus bas s'y stabilise :

- Quand la connexion a dû redescendre d'un bitpool ou d'un niveau, ce palier n'est réessayé qu'après 10 s.
- Ce délai double à chaque nouvel échec à ce palier, jusqu'à 2 minutes.
- Après une minute sans problème à ce palier, le délai repart de zéro.

### Découverte des appareils

Mettez d'abord le casque en mode d'association.

```bash
# Appareils à proximité, trouvés avec l'adaptateur USB (10 secondes ; --scan 20 pour plus longtemps)
bluecaster-core.exe --cli --scan
```

### Toutes les options {#all-options}

| Option | Description |
|:-------|:------------|
| `-d <addr>` | Adresse Bluetooth du casque / du récepteur (`AA:BB:CC:DD:EE:FF` ; par défaut : le premier appareil audio associé à Windows) |
| `--device-name <name>` | Le nom de l'appareil, avec `-d`, comme pour un appareil enregistré |
| `--noise-control <mode>` | AirPods : passe à ce mode de contrôle du bruit (`off`, `anc`, `transparency`, `adaptive`) dès que les écouteurs le prennent en charge |
| `-l` | Lister les appareils Bluetooth associés à Windows et quitter |
| `-u <adapter>` | L'adaptateur USB à utiliser lorsque plusieurs ont WinUSB : ID d'instance, chemin du périphérique ou `VID:PID` (p. ex. `0bda:8771`) |
| `-c <codec>` | `ldac`, `aptxhd`, `aptxll`, `aptx`, `aptxad`, `aac`, `sbcxq`, `sbc`, `lhdcv5`, `opus`, `opus05`, `faststream`, `auto` (par défaut : `auto`) |
| `-q <mode>` | Qualité : `hq` (Haute, par défaut) ; LDAC et LHDC V5 aussi `sq` (Moyenne) et `mq` (Basse), LHDC V5 aussi `mhq` (Moyenne-haute) ; aptX Adaptive aussi `ll` (Faible latence). Les autres codecs traitent tout niveau comme `hq` |
| `-a` | ABR (LDAC, LHDC V5 et aptX Adaptive ; SBC / SBC XQ : bitpool adaptatif) |
| `--fallback` | Si le casque ne propose pas le codec `-c`, se replier sur le meilleur codec qu'il propose, comme l'application, au lieu de s'arrêter avec une erreur |
| `-m <mode>` | Mode de capture : `loopback` (par défaut), `virtual`, `app` |
| `--audio-device <id>` | Périphérique de rendu pour `-m virtual` |
| `--app <exe>` | Exécutable pour `-m app` (p. ex. `spotify.exe`) |
| `--headset-mic` | Micro du casque (voir [Périphériques audio](#audio-devices)) : joue le micro du casque dans `--mic-output` ; pendant ce temps, un appareil classique joue en qualité d'appel. Avec `--le-audio`, utilise la configuration LE Audio qui transporte aussi le micro |
| `--mic-output <nom>` | Le périphérique de sortie dans lequel le micro est joué, par une partie de son nom (p. ex. `"CABLE Input"` ; par défaut : la sortie par défaut de Windows), ou un fichier `.wav` à écrire |
| `--voice-codec <cvsd\|msbc\|lc3_swb>` | Avec `--headset-mic`, un appareil classique : le meilleur codec d'appel à utiliser (le suivant de moindre qualité si le casque ne le prend pas en charge ; par défaut : le meilleur pris en charge des deux côtés) |
| `--mic-rate <Hz>` | Avec `--headset-mic --le-audio` : la fréquence d'échantillonnage du micro (p. ex. `16000` ; si le casque ne la prend pas en charge, la première fréquence qu'il prend en charge est utilisée) |
| `--mic-gain <dB>` | Avec `--headset-mic` : le gain du micro (de -12 à 24 ; 0 par défaut) |
| `--mic-noise-suppression` | Avec `--headset-mic` : réduit le bruit du micro |
| `--rate <hz>` | Fréquence d'échantillonnage de la capture (par défaut : 48 kHz, ou une autre fréquence annoncée par l'appareil s'il n'a pas 48 kHz) |
| `--bits <16\|24>` | Profondeur de bits (par défaut : 24 lorsque le codec le permet) |
| `--max-packet <bytes>` | Taille max. des paquets média, 679-1679, 1023 par défaut (voir [Taille max. des paquets média](#max-packet)) |
| `--sbc-blocks <n>`, `--sbc-subbands <n>`, `--sbc-alloc <method>`, `--sbc-bitpool <n>` | Structure des trames SBC / SBC XQ : blocs 4/8/12/16 (16 par défaut), sous-bandes 4/8 (8 par défaut), allocation `loudness` (par défaut) ou `snr`, bitpool (par défaut : selon la qualité) |
| `--sbc-mode <mode>` | Mode de canal SBC : `joint_stereo` (par défaut), `stereo`, `mono` (le double canal est `-c sbcxq`) |
| `--afh <auto\|off\|6,11>` | Classification des canaux AFH par l'hôte (voir [Qualité de liaison et AFH](#link-quality)) |
| `--remote-sink <host[:port]\|auto>` | Afficher ce que reçoit le récepteur pair ; sans `-d`, diffuser vers ce récepteur (voir [Test avec récepteur pair](#receiver)) |
| `--scan [seconds]` | Lister les appareils à proximité et quitter (10 secondes par défaut) |
| `--probe` | Enregistrer dans `logs\probe\` ce que l'adaptateur répond aux commandes de lecture et quitter, pour les adaptateurs que BlueCaster ne peut pas encore utiliser (voir [Ajouter la prise en charge d'une puce](chip-support)) |
| `--script <file>`, `--allow-writes` | Exécuter un script de puce sur l'adaptateur, enregistrer son rapport et quitter ; `--allow-writes` laisse s'exécuter les lignes susceptibles de modifier la puce (voir [Ajouter la prise en charge d'une puce](chip-support#chip-scripts)) |
| `-h` | Afficher l'aide. L'aide liste aussi les options LE Audio (voir [LE Audio](#le-audio)) |
| `--services` | Lister, une fois le flux lancé, les services que l'appareil indique en SDP |

#### Options pour le développement et les tests {#cli-dev-options}

Voir [Compilation](building#emu).

| Option | Description |
|:-------|:------------|
| `--hci-tcp <host:port>` | Un contrôleur virtuel via TCP au lieu de l'adaptateur WinUSB |
| `--test-tone` | 1 kHz à gauche / 1,5 kHz à droite au lieu de l'audio capturé |
| `--duration <s>` | Arrêt après ce nombre de secondes |
| `--sessions <n>` | Diffuser n fois de suite, comme Déconnecter / Connecter dans l'application |
| `--restart` | Avec `--sessions` : redémarrer le Bluetooth entre les sessions |
| `--restart-on-link` | Relancer la session dès que sa liaison est établie, comme lorsqu'un réglage change pendant la connexion |
| `--wait-off` | Éteindre le casque ne met pas fin à l'exécution |
| `--eq <Hz>:<dB>[:<Q>[:<type>]],...` | L'égaliseur activé avec ces points ; type `peak`, `lowshelf`, `highshelf`, `highpass` ou `lowpass` |
| `--hci-capture <file.pklg>` | Capture HCI de toute l'exécution |

#### Sans --cli {#without-cli}

- Sans `--cli`, `bluecaster-core.exe` s'exécute comme programme résident et lance aussi la fenêtre.
- `--background` ne lance que l'icône de la zone de notification. **Démarrer avec Windows** l'utilise lorsque **Démarrer dans la zone de notification** est activé.
- `bluecaster-core.exe --quit` demande à un BlueCaster en cours d'exécution d'arrêter la diffusion et de quitter. Le programme d'installation l'utilise.

## Modes de capture {#capture-modes}

Le mode de capture détermine quel audio arrive au casque. BlueCaster propose quatre modes, choisis comme **Source de sortie** dans **Périphériques audio** : **Sortie par défaut de Windows** (en premier, à part), ou une entrée sous **Sorties audio**, **Périphérique virtuel** ou **Application**. Chaque mode capture l'audio à un endroit différent du trajet audio :

| Mode | Ce qui est enregistré |
|:-----|:----------------|
| Sortie par défaut de Windows | Ce que joue le périphérique de sortie par défaut de Windows : toutes les applications mixées |
| Périphérique virtuel | Ce que les applications envoient vers le périphérique choisi (p. ex. VB-CABLE) |
| Un périphérique audio | Ce que joue un périphérique de sortie (haut-parleurs, casque USB, téléviseur, ...) |
| Application | Uniquement ce que joue une application (et ses processus enfants), après son propre traitement. Nécessite Windows 11 ou Windows 10 version 2004 (build 19041) ou ultérieure |

```mermaid
---
config:
  flowchart:
    wrappingWidth: 480
    rankSpacing: 30
---
flowchart TD
    apps["Applications"] --> out["Périphérique de sortie<br>(haut-parleurs, téléviseur HDMI, ...)"]
    apps --> virt["Périphérique virtuel<br>(VB-CABLE, ...)"]
    out --> there["Y joue aussi"]
    out -.->|"Sortie par défaut<br>de Windows /<br>un périphérique audio"| bc["BlueCaster"]
    virt -.->|"Périphérique virtuel"| bc
    apps -.->|"Application :<br>une seule application"| bc
    bc --> hp["Casque Bluetooth"]
```

- **Périphériques audio** affiche la même explication sous **Source de sortie**.
- Un nouvel appareil capture la **Sortie par défaut de Windows**, ce qui fonctionne sans rien installer d'autre. Si un câble virtuel est installé, voir [Câbles pour le micro](#microphone-cables) pour savoir avec quoi démarre un nouvel appareil. Vous pouvez choisir une autre source dans **Périphériques audio**.
- Sous Périphérique virtuel, la liste **Source de sortie** ne propose que les périphériques que BlueCaster détecte comme périphériques audio virtuels.

{: .note }
Capturer la **Sortie par défaut de Windows** copie l'audio. L'audio n'est pas retiré du périphérique de sortie par défaut, et y est donc aussi joué (haut-parleurs, casque filaire, téléviseur HDMI, ...). Pour ne l'entendre que dans le casque Bluetooth, utilisez un périphérique virtuel comme VB-CABLE.

### Sortie par défaut de Windows pendant la connexion {#default-output-while-connected}

Avec un périphérique virtuel ou un périphérique audio, **Définir comme sortie par défaut de Windows pendant la connexion** fait du périphérique choisi la sortie par défaut de Windows pendant la diffusion. Les applications jouent alors vers lui sans que vous changiez les paramètres de Windows.

- Quand la diffusion s'arrête, BlueCaster rétablit le périphérique par défaut précédent.
- L'interrupteur est disponible en mode développeur. Quand le mode développeur est désactivé, il est toujours activé, quel que soit son réglage.
- Le périphérique de communication par défaut (utilisé par les applications d'appel) n'est pas modifié.
- Certaines applications continuent de jouer sur le périphérique précédent jusqu'à leur redémarrage.
- Si BlueCaster se ferme de manière inattendue, le périphérique par défaut n'est pas rétabli. Modifiez-le dans les paramètres de son de Windows.
- Windows n'a pas d'API publique pour changer le périphérique par défaut. BlueCaster utilise l'interface non documentée IPolicyConfig, comme d'autres outils de changement de périphérique audio (Windows 10 et 11).

### Câbles virtuels {#virtual-cables}

Nous recommandons le **Hi-Fi Cable** de VB-Audio pour le son, car c'est lui qui ajoute le moins de latence. Il figure sous le nom *HiFi-Cable & ASIO-Bridge* sur [la page de VB-Audio](https://vb-audio.com/Cable/). Pour le micro du casque, nous recommandons **VB-CABLE**.

- Tant que l'un des deux câbles manque, **Périphériques audio** et l'assistant de configuration affichent un avertissement qui ne peut pas être fermé. Une fois les deux installés, une ligne verte le confirme.
- **Développeur > Réglages de l'app > Masquer l'avertissement sur les périphériques audio virtuels** masque l'un comme l'autre.
- Le lien **En savoir plus** de l'avertissement présente les deux câbles. La même fenêtre s'ouvre aussi depuis **À propos**.

Installation et suppression :

- **Installer**, pour VB-CABLE, télécharge le paquet VB-CABLE depuis le site de VB-Audio (1,3 Mo) et l'installe tel quel, avec une demande d'autorisation administrateur.
  - Si le téléchargement échoue, **Télécharger** ouvre à la place la page de VB-Audio.
  - Si le câble n'apparaît pas, redémarrez Windows.
- Pour le Hi-Fi Cable, **Télécharger** ouvre la page de VB-Audio. Le Hi-Fi Cable est installé avec ASIO Bridge, le programme qui l'accompagne.
- Un câble installé propose **Désinstaller**. Le programme d'installation de VB-Audio supprime alors le câble, puis BlueCaster recherche les modifications matérielles comme le Gestionnaire de périphériques (une seule demande d'autorisation administrateur). Si le câble figure encore dans la liste ensuite, redémarrez Windows.
- Un appareil qui utilisait un câble supprimé est configuré de nouveau avec les câbles restants, comme un nouvel appareil.

{: .note }
Les deux câbles sont des donationwares de VB-Audio ([vb-cable.com](https://vb-cable.com/)), comme l'indique **À propos**, et les dons vont à VB-Audio. Dans une entreprise ou une autre organisation, VB-Audio demande une licence par installation ([licences](https://vb-audio.com/Services/licensing.htm)).

### Sorties audio {#sound-devices}

Une sortie inutilisée, comme l'audio HDMI d'un écran, peut remplacer un câble virtuel.

- Sous **Sorties audio**, la liste **Source de sortie** propose chaque périphérique de sortie de Windows une seule fois. Le câble 16 canaux de VB-CABLE n'apparaît qu'avec **Développeur > Réglages de l'app > Afficher tous les appareils audio dans les listes de sources**.
- BlueCaster enregistre ce que joue le périphérique choisi. Comme pour un périphérique virtuel, BlueCaster fait du périphérique choisi la sortie par défaut de Windows pendant la diffusion (voir [Sortie par défaut de Windows pendant la connexion](#default-output-while-connected)).
- **Synchro du volume Windows** synchronise le volume de ce périphérique.
- Si le périphérique est absent à la connexion (débranché ou désactivé), BlueCaster envoie la **Sortie par défaut de Windows** à la place, et l'état de la connexion le signale. **Périphériques audio** affiche le périphérique comme non connecté.

{: .warning }
Les périphériques audio et les périphériques virtuels utilisent le mode partagé de WASAPI. Avec la fréquence d'échantillonnage sur Auto (sélection automatique comprise), BlueCaster demande 48 kHz ou, si le casque n'a pas 48 kHz, une autre fréquence qu'il annonce (44,1 kHz en premier). WASAPI rééchantillonne le **format par défaut** du périphérique à cette fréquence. Pour utiliser LDAC à 96 kHz, choisissez 96 kHz dans les réglages du codec. Inutile de changer le **format par défaut** dans **Paramètres Son > Propriétés du périphérique > Avancé**.

### Mode exclusif {#exclusive-mode}

Une application qui joue en mode exclusif (souvent appelé « WASAPI Exclusive ») envoie son audio directement au périphérique, sans passer par le mélangeur de Windows. BlueCaster ne peut alors pas enregistrer cet audio depuis le périphérique.

- Avec un câble virtuel, BlueCaster enregistre à la place le côté enregistrement du câble (*CABLE Output*), qui reçoit toujours l'audio de l'application. Dès que l'application libère le câble, BlueCaster enregistre de nouveau le câble automatiquement.
- La plupart des périphériques audio n'ont pas de côté enregistrement de ce type. Tant que l'application occupe le périphérique, le casque ne reçoit aucun son, et l'Accueil signale sous le casque qu'une autre application a le contrôle exclusif du périphérique.

Pour éviter cela :

1. Ouvrez **Panneau de configuration > Son**.
2. Dans l'onglet **Lecture**, sélectionnez le périphérique et cliquez sur **Propriétés**.
3. Dans l'onglet **Avancé**, décochez **Autoriser les applications à prendre le contrôle exclusif de ce périphérique**.

Vous pouvez aussi passer l'application en mode partagé dans ses réglages audio.

### Mélangeur de volume et coupure de la sortie {#volume-mixer}

En mode développeur, avec **Développeur > Réglages de l'app > Utiliser le mélangeur de volume** activé, BlueCaster peut couper la sortie du PC et régler le volume de chaque application.

- **Couper le son de la sortie par défaut de Windows pendant la connexion** (sur l'écran **Mélangeur de volume** ; désactivé par défaut) coupe ce périphérique pendant la diffusion et rétablit son son quand la diffusion s'arrête.
  - La coupure s'applique à toutes les sources de capture, sauf le signal de test.
  - La coupure ne change rien à ce que capture BlueCaster.
- La touche de coupure du son de Windows coupe alors plutôt le casque : BlueCaster envoie du silence. Appuyez de nouveau sur la touche pour reprendre. Le périphérique reste coupé.
- Les touches de volume, qui rétablissent aussi le son dans Windows, laissent le périphérique coupé, et le casque continue de jouer.
- Avec un appareil LE Audio, la touche de coupure du son ne fait que maintenir le périphérique coupé.
- Un périphérique que vous aviez coupé vous-même reste coupé.
- Quand le mode développeur est désactivé, la coupure ne s'applique jamais, quel que soit ce réglage.
- L'écran **Mélangeur de volume** et le volet règlent le volume de chaque application, avec ou sans la coupure. Ils continuent de fonctionner quand la sortie est coupée, alors que le mélangeur de Windows peut couper le son dans ce cas.
- Si la sortie par défaut de Windows est un périphérique virtuel, la couper peut aussi rendre le flux muet. Désactivez alors la coupure.

{: .warning }
Si BlueCaster se ferme de manière inattendue, le périphérique reste coupé. Rétablissez le son dans Windows.

### Mode Application {#application-mode}

Le mode Application envoie l'audio d'une seule application, par exemple un lecteur de musique, un navigateur ou une application d'effets.

1. Dans **Périphériques audio**, ouvrez la liste **Source de sortie**. Sous Application, la liste affiche les applications qui lisent de l'audio en ce moment.
2. Si votre application n'y est pas, lancez-y une lecture et cliquez sur **Actualiser** à côté de la liste.
3. Choisissez l'application.

- Les processus enfants de l'application sont inclus : un navigateur qui lit l'audio depuis un processus séparé fonctionne donc aussi.
- L'application n'a pas besoin d'être lancée. BlueCaster se connecte quand même au casque et commence l'envoi dès que l'application démarre.
- Si l'application se ferme pendant la diffusion, BlueCaster reste connecté et reprend l'application lorsqu'elle redémarre.
- L'application continue aussi de jouer sur son propre périphérique de sortie. Pour ne l'entendre que dans le casque, coupez le son de ce périphérique de sortie (son volume principal). Cela ne change rien à ce que capture BlueCaster.
- Le curseur de l'application dans le mélangeur de volume de Windows règle le niveau envoyé au casque (et celui de son périphérique de sortie).
- Le volume principal et les touches de volume ne modifient pas l'audio envoyé. Avec **Synchro du volume Windows** activée, ils règlent plutôt le volume du casque (voir [Volume](#volume)).
- Windows convertit l'audio à la fréquence d'échantillonnage demandée par BlueCaster : le format du périphérique dans les paramètres de son ne la limite donc pas.
- Windows 10 avant la version 2004 (build 19041) ne permet pas la capture par application. Sur ces versions, la connexion d'un appareil réglé sur la capture Application affiche une erreur qui vous demande de choisir une autre source de sortie.

{: .warning }
Ne coupez pas le son de l'application dans le mélangeur de volume de Windows, sinon le casque ne reçoit que du silence.

### Volume {#volume}

Pendant la diffusion, le curseur **Volume** de l'Accueil et du volet de la zone de notification règle le volume du casque lui-même. L'audio envoyé garde donc toute sa résolution.

- Le curseur fonctionne si le casque prend en charge le volume absolu AVRCP. Sinon, il reste désactivé.
- Le haut-parleur à côté du curseur coupe le son (volume 0 sur le casque) et le rétablit (au volume précédent).
- Au volume 0, BlueCaster envoie du silence, car de nombreux casques jouent encore faiblement à leur volume le plus bas. Cela vaut quelle que soit la façon dont le volume 0 a été réglé : le haut-parleur, le curseur, Windows ou les boutons du casque.
- Le curseur suit aussi les boutons de volume et les commandes tactiles du casque.
- BlueCaster enregistre le volume de chaque appareil audio et le rétablit dès que l'appareil se connecte, avant tout envoi d'audio. Le volume d'un appareil ne se reporte donc pas sur un autre.

#### Synchro du volume Windows {#windows-volume-sync}

**Synchro du volume Windows** (dans **Périphériques audio**, pour tous les appareils ; activée par défaut) lie un volume Windows au volume du casque pendant la diffusion : les deux bougent ensemble. Quand la synchronisation est désactivée, le volume Windows et le volume du casque sont indépendants.

Le volume Windows synchronisé est celui du périphérique que BlueCaster capture :

| Source de sortie | Volume synchronisé |
|:--------------|:--------------|
| **Sortie par défaut de Windows**, une application | Le périphérique de sortie par défaut |
| Un périphérique virtuel, un périphérique audio | Le périphérique choisi |

- Les boutons et gestes de volume du casque, ainsi que le curseur **Volume**, modifient le volume Windows synchronisé. Déplacer le curseur de ce volume dans les paramètres de son modifie le volume du casque.
- Les touches de volume et le menu volant de volume de Windows agissent toujours sur le périphérique de sortie par défaut. Ils ne modifient le volume du casque que si le périphérique de sortie par défaut est celui qui est synchronisé. C'est toujours le cas, sauf avec un périphérique virtuel ou un périphérique audio sans **Définir comme sortie par défaut de Windows pendant la connexion**.
- Au début de la diffusion, le casque prend le volume Windows. À l'arrêt de la diffusion, le périphérique retrouve son volume précédent.
- L'audio est capturé avant l'application du volume Windows : il n'est donc atténué qu'une seule fois, sur le casque.
- Si le volume synchronisé modifie aussi l'audio capturé, le volume s'applique deux fois. Désactivez alors la synchronisation (voir [Applications d'effets à l'échelle du système](#effects-apps)).
- La coupure du son n'est pas synchronisée : couper le son du périphérique de sortie rend le PC silencieux sans couper le son du casque.
- Les versions précédentes permettaient à un appareil de suivre le volume d'un autre périphérique de sortie (en mode développeur). Ce choix n'est plus utilisé.

### Boutons du casque {#headphone-buttons}

Les commandes lecture/pause, piste suivante et piste précédente du casque contrôlent la lecture sur le PC pendant la diffusion. Il peut s'agir de boutons ou de gestes tactiles, p. ex. un double appui sur le WH-1000XM4. BlueCaster les transmet à Windows sous forme de touches multimédias, qui vont à l'application affichée dans les contrôles multimédias de Windows (Spotify, un navigateur, un lecteur multimédia...). La commande Stop est transmise elle aussi.

- Lecture et pause agissent toutes deux comme la touche Lecture/Pause de Windows. Un appui bascule donc toujours entre lecture et pause, même si le casque se trompe sur l'état actuel.
- BlueCaster indique au casque si de l'audio est en cours de lecture, selon qu'il y a de l'audio à capturer. Les casques qui se mettent en pause quand vous les retirez envoient ainsi la bonne commande.
- L'avance et le retour rapides (bouton maintenu) n'ont pas de touche multimédia Windows et sont ignorés.
- Les gestes de volume modifient le volume propre du casque. Avec **Synchro du volume Windows**, le volume Windows synchronisé suit (voir [Volume](#volume)).
- Pour désactiver les boutons, utilisez **Périphériques audio > Contrôler la lecture avec les boutons de l'appareil audio** (un seul interrupteur pour tous les appareils). Faites-le par exemple si un autre programme réagit aussi aux touches multimédias et qu'elles agissent deux fois.
- Les boutons nécessitent que le casque prenne en charge AVRCP, ce qui est le cas de presque tous. Sinon, la diffusion fonctionne normalement, simplement sans les boutons.

### Applications d'effets à l'échelle du système {#effects-apps}

Une application d'effets à l'échelle du système (égaliseur, amélioration du son, son surround virtuel, ...) installe généralement son propre périphérique de sortie virtuel. Les autres applications jouent vers ce périphérique. L'application d'effets traite l'audio et envoie le résultat vers le périphérique de sortie que vous choisissez dans l'application d'effets.

Le mode choisi dans BlueCaster détermine si le casque reçoit les effets :

| Réglage | Ce qui arrive au casque |
|:--------|:----------------------------|
| Périphérique virtuel : le périphérique virtuel propre à l'application d'effets | L'audio **avant** les effets : ce que les applications envoient à l'application d'effets |
| Application : l'application d'effets | L'audio **après** les effets : ce que joue l'application d'effets (recommandé) |
| Périphérique virtuel : le périphérique de sortie de l'application d'effets (p. ex. VB-CABLE défini comme sa sortie) | L'audio après les effets (pour les versions de Windows sans mode Application) |

En mode Application, le périphérique de sortie de l'application d'effets peut être n'importe lequel. BlueCaster prend ce que joue l'application, et non ce que joue le périphérique : le périphérique ne sert qu'à donner une destination à l'audio.

- Pour que le PC ne joue pas le son en même temps, choisissez une sortie que personne n'écoute (p. ex. l'audio HDMI d'un écran), ou coupez le volume principal de ce périphérique.
- Un périphérique virtuel comme VB-CABLE convient aussi comme destination silencieuse, mais il n'est pas nécessaire.
- Le périphérique doit être activé et connecté.

Si le périphérique virtuel propre à l'application d'effets est le périphérique de sortie par défaut de Windows, son volume atténue aussi ce que reçoit l'application d'effets. Avec **Synchro du volume Windows** activée, un changement de volume s'applique alors deux fois : à l'entrée de l'application d'effets et sur le casque. Désactivez la synchronisation, et utilisez plutôt le volume du casque ou le curseur **Volume**.

#### Pourquoi BlueCaster n'a pas son propre périphérique de sortie virtuel {#no-virtual-device}

Une entrée « casque Bluetooth » dans la liste des périphériques de sortie de Windows, qu'une application d'effets pourrait choisir directement, nécessiterait un pilote audio en mode noyau. BlueCaster n'en inclut pas :

- Écrire et maintenir un pilote audio noyau est un travail considérable, et un bogue dans ce pilote peut faire planter Windows (écran bleu).
- Windows 10 et 11 ne chargent que des pilotes signés par Microsoft. Obtenir cette signature nécessite un certificat de signature de code EV (plusieurs centaines de dollars US par an) et un compte Microsoft Partner Center, normalement enregistré au nom d'une entreprise.
- Le seul moyen de se passer de la signature est le mode de signature de test de Windows, qui réduit la sécurité du système et empêche certains logiciels de fonctionner (p. ex. les jeux avec anti-triche). BlueCaster ne s'appuiera pas dessus.

Le mode Application, ou un périphérique virtuel gratuit comme VB-CABLE, couvre le même besoin.

## Comparaison des codecs

| Codec | Idéal pour | Contrepartie |
|:------|:---------|:----------|
| LHDC V5 | Débit et fréquence d'échantillonnage les plus élevés (jusqu'à 1000 kbps, 192 kHz) | Peu d'appareils ; nécessite une connexion stable |
| LDAC (HQ) | La meilleure qualité audio sur de nombreux appareils Sony et orientés Android | Latence plus élevée, nécessite une connexion stable |
| LDAC (ABR) | Qualité + stabilité | Le débit varie selon la connexion |
| aptX Adaptive | Haute qualité avec un mode faible latence, sur les appareils à base de Qualcomm | Le débit varie selon la liaison |
| Opus | Efficace, bonne qualité à 256 kbps | Peu de récepteurs (Opus A2DP d'Android, PipeWire) |
| aptX HD | Haute qualité, plus large compatibilité | 576 kbps fixe |
| aptX | La plus large compatibilité aptX | 16 bits, 352/384 kbps |
| aptX LL | Jeux, vidéo (faible latence) | Qualité audio moindre (16 bits) |
| AAC | Appareils Apple, bonne efficacité | Qualité moyenne |
| SBC XQ | Bien meilleur que SBC sur tout appareil dont le SBC le permet | Nécessite le double canal et un bitpool ≥ 29 ; ~385-552 kbps |
| SBC | Compatibilité maximale | Qualité audio la plus faible |

L'écran **Codecs** présente la même comparaison sous forme de trois barres sur chaque carte de codec.

## Famille aptX et aptX Adaptive {#aptx-compatibility}

BlueCaster prend en charge trois codecs aptX encodés avec [libopenaptx](https://github.com/pali/libopenaptx), ainsi que l'aptX Adaptive, encodé avec l'encodeur d'[AKS-Logic/aptx-adaptive-linux](https://github.com/AKS-Logic/aptx-adaptive-linux).

{: .warning }
**aptX HD et aptX Low Latency** suivent les implémentations d'Android / PipeWire et réussissent les tests d'aller-retour encodage/décodage, mais n'ont pas encore été vérifiés avec un vrai casque.

{: .note }
**Seul l'aptX classique vous intéresse ?** Windows 10 prend déjà en charge l'aptX classique dans sa pile Bluetooth intégrée (pas aptX HD, aptX LL ni aptX Adaptive) : BlueCaster n'est donc pas nécessaire pour cela. BlueCaster sert surtout pour LDAC, aptX HD et aptX Low Latency.

| Codec | Vendor ID / Codec ID | En-tête RTP | État |
|:------|:---------------------|:-----------|:-------|
| aptX Adaptive | 0x000000D7 / 0x00AD | Oui | Pris en charge (265-427 kbps, 48 / 96 kHz, 24 bits) |
| aptX HD | 0x000000D7 / 0x0024 | Oui | Pris en charge (576 kbps, entrée 24 bits) |
| aptX | 0x0000004F / 0x0001 | Non | Pris en charge (352/384 kbps à 44,1/48 kHz) |
| aptX Low Latency | 0x0000000A ou 0x000000D7 / 0x0002 | Non | Pris en charge (352 kbps) |

### aptX Adaptive {#aptx-adaptive}

{: .note }
**L'aptX Adaptive est confirmé avec un vrai casque en 48 kHz :** un utilisateur l'a diffusé vers des EarFun Air Pro 4+ sur la 2.0.2-beta.6 sans coupure ni saccade, aussi stable que l'aptX classique ([#86](https://github.com/SeiyaFunaokaJP/BlueCaster/issues/86)). Le 96 kHz (Haute, 646 kbps) est lui aussi confirmé avec un vrai casque ([#86](https://github.com/SeiyaFunaokaJP/BlueCaster/issues/86)). [Vos retours sont les bienvenus](https://github.com/SeiyaFunaokaJP/BlueCaster/issues/11).

- **Le choisir** : Auto choisit l'aptX Adaptive quand le casque ne propose ni LHDC V5 ni LDAC. Vous pouvez aussi choisir **aptX Adaptive** dans **Codecs**, ou utiliser `-c aptxad`.
- **Format** : 48 kHz stéréo, 24 bits. Une demande en 44,1 kHz est capturée en 48 kHz. Auto, sélection automatique comprise, diffuse en 48 kHz.
- **96 kHz** : en Haute uniquement, jamais en Faible latence. BlueCaster utilise 96 kHz quand vous le choisissez dans les réglages du codec (CLI `--rate 96000`) et que le casque est un récepteur R2 qui l'annonce (aptX Adaptive R2). Les réglages ne le proposent que dans ce cas.
- **Casques** : récepteurs R1 (sans extension de capacités, p. ex. B&W Px7 S2e) et récepteurs R2 (flux binaire R2).

| Qualité (**...** / `-q`) | Récepteurs R1 | Récepteurs R2 | Paquets |
|:-------------------------|:---------|:---------|:--------|
| Haute (`hq`) | 427 kbps | 427 kbps | 12 ms, 656 octets |
| Faible latence (`ll`) | 265 kbps | 270 kbps | 10 ms, 348 octets |

- `ll` n'est utilisé que par aptX Adaptive. Les autres codecs le traitent comme Haute.
- Les niveaux Standard et Mobile (R1 364 / 318 kbps, R2 270 / 204 kbps) ne sont plus proposés comme qualités. Un appareil enregistré avec l'un d'eux, ainsi que `-q sq` / `-q mq`, fonctionnent en Haute. L'ABR continue de passer par ces niveaux.

**ABR** (réglage **ABR** du codec, `-a` en CLI) :

- En Haute, le débit descend d'un niveau (Standard, puis Mobile, pas en dessous) tant que la file d'envoi contient 3 paquets ou plus, au plus toutes les ~0,5 s.
- Le débit remonte d'un niveau (jusqu'à Haute) après ~3 s avec au plus un paquet en file.
- Faible latence n'a pas d'ABR.

<details markdown="1">
<summary>Encodeur et tests</summary>

- L'encodeur est l'encodeur aptX Adaptive en Rust pur d'[AKS-Logic/aptx-adaptive-linux](https://github.com/AKS-Logic/aptx-adaptive-linux) (MIT).
- L'amont le décrit comme une réimplémentation en salle blanche dont les tables numériques ont été reconstituées à partir de binaires Qualcomm distribués, obtenus légalement, et de captures radio. Aucun code, SDK ni binaire de Qualcomm n'est inclus (voir [Licences](licenses)).
- L'aptX Adaptive réussit les tests unitaires, la suite de tests bit à bit de l'amont et le test de bout en bout avec le récepteur Bluetooth virtuel (`tools/emu`).
- Le test de bout en bout vérifie l'en-tête RTP, la taille des paquets et les types de trames. L'audio n'est pas décodé, faute de décodeur ouvert.
- L'amont indique que l'encodeur fonctionne sous Linux / PipeWire avec les Bose QuietComfort Ultra (1re génération) et B&W Px7 S2e à 48 kHz, en Haute et en Faible latence.

</details>

### Il n'y a pas de « repli » de l'aptX Adaptive vers l'aptX

Lorsque BlueCaster se connecte, le casque annonce une **liste de codecs** (stream endpoints AVDTP). BlueCaster choisit un codec dans cette liste. L'aptX Adaptive et l'aptX classique y sont des entrées distinctes : le codec ne peut donc pas se « replier » de l'un vers l'autre :

- **Le casque propose aussi l'aptX classique** -- C'est le cas de nombreux casques aptX Adaptive, car Qualcomm présente l'aptX Adaptive comme rétrocompatible avec l'aptX / aptX HD. Auto choisit l'aptX Adaptive, classé au-dessus de l'aptX HD et de l'aptX (voir [Sélection automatique](#auto-select)). L'aptX classique est utilisé si vous le choisissez, en tant que codec distinct de la liste du casque, et non comme un mode réduit de l'aptX Adaptive.
- **Le casque ne propose que l'aptX Adaptive** (ni aptX classique, ni aptX HD, ni aptX LL) -- si vous choisissez l'aptX, BlueCaster se replie sur le meilleur codec proposé (dans l'ordre de l'appareil sur l'écran **Codecs**), en général l'aptX Adaptive lui-même.

### Codec choisi explicitement mais non proposé {#codec-fallback}

Lorsque vous demandez un codec précis que le casque ne propose pas :

| Où | Comportement |
|:------|:---------|
| Application (**Codecs**, Auto désactivé) | Se connecte avec le premier codec proposé par le casque dans l'ordre de l'appareil, comme le ferait Auto. Le badge du codec indique brièvement quel codec est utilisé à la place, et pourquoi |
| CLI (`-c <codec>`) | S'arrête avec une erreur (« Device does not support ... »). Si vous avez demandé aptX, aptX HD ou aptX LL et que le casque ne propose que l'aptX Adaptive, le message le précise. Ajoutez `--fallback` pour vous replier comme l'application, ou utilisez `-c auto` |

Dans l'application :

- L'ordre de l'appareil est l'ordre de priorité d'Auto, sauf si vous avez fait glisser les cartes.
- Par exemple, avec Opus choisi et un casque qui propose aptX Adaptive, aptX, AAC et SBC, BlueCaster utilise aptX Adaptive, et non aptX (le codec situé juste sous Opus). Avec SBC XQ placé en premier, BlueCaster utilise SBC XQ.
- Le repli vaut pour un codec choisi pendant que le casque le proposait. L'écran **Codecs** affiche alors comme choisi le codec utilisé.
- Une carte choisie alors que le casque ne proposait pas ce codec (lors de sa dernière connexion) est demandée quand même, sans repli. Si le casque la refuse, la connexion s'arrête avec une erreur.

```mermaid
---
config:
  flowchart:
    wrappingWidth: 480
    rankSpacing: 30
---
flowchart TD
    q{"Le casque propose-t-il<br>le codec choisi ?"}
    q -->|"Oui"| use["Se connecte avec"]
    q -->|"Non"| how{"Comment a-t-il été choisi ?"}
    how -->|"Application : carte<br>choisie quand il<br>était proposé"| fb["Premier codec proposé<br>dans l'ordre de l'appareil,<br>comme Auto ; le badge<br>du codec dit pourquoi"]
    how -->|"Application : carte<br>choisie quand il<br>n'était pas proposé"| force["Demandé quand même ;<br>erreur s'il est refusé"]
    how -->|"CLI: -c"| cli["Erreur<br>(--fallback : comme l'application)"]
```

<details markdown="1">
<summary>Versions précédentes</summary>

- Les versions précédentes avaient à la place l'option **Utiliser un autre codec pris en charge si celui-ci n'est pas disponible**. Le repli est désormais toujours actif.
- Certaines préversions de la 2.0.2 se repliaient sur le codec situé juste sous celui choisi, plutôt que sur le meilleur.

</details>

### Codec absent quand le casque est connecté à un autre appareil {#sep-in-use}

Un codec peut manquer parce que le casque est aussi connecté à un téléphone ou à un autre PC.

- Le casque propose chaque codec sur un stream endpoint (SEP).
- Lors d'une double connexion (multipoint), un endpoint qui diffuse vers le téléphone ou le PC est signalé comme **en cours d'utilisation**. Son codec reste inutilisable tant que ce flux n'est pas arrêté.
- Certains casques ne proposent en outre les codecs haute résolution (LDAC, L2HC, ...) que lorsqu'un seul appareil est connecté.

BlueCaster écrit alors dans le journal :

```
remote SEP 6: sink audio, IN USE (codec not queried)
remote SEPs in use by another connection: 1 of 6 audio sink SEP(s); ...
capability discovery complete (LDAC=false ... , 1 of 6 audio sink SEP(s) in use)
```

L'erreur indique que des endpoints sont utilisés par un autre appareil. Pour corriger cela :

1. Déconnectez le casque du téléphone / PC, ou désactivez la double connexion dans l'application du casque.
2. Reconnectez-vous.

- Un PC dont le Bluetooth intégré est encore associé au casque compte aussi comme un autre appareil.
- Les casques Sony comme le WH-1000XM4 ne proposent pas LDAC lorsque **Connexion simultanée à 2 appareils** (multipoint) est activée. Désactivez-la dans l'application Sony Sound Connect, puis reconnectez-vous.
- Certains modèles, comme le WH-1000XM6, prennent en charge LDAC avec le multipoint.
- L'application des écouteurs (batterie, réduction de bruit, EQ) a besoin de sa propre liaison avec les écouteurs, depuis le téléphone ou depuis le Bluetooth intégré de ce PC. Tant que cette liaison est active, les écouteurs sont en connexion double, et les changements de codec dans BlueCaster peuvent prendre plus de temps ou échouer. Déconnectez le téléphone, ou fermez l'application, avant de changer de codec.
- [EncoDeck](works-with), lui, pilote les écouteurs par la liaison de BlueCaster et n'ajoute donc pas de seconde connexion.

### Fréquence d'échantillonnage

- aptX, aptX HD et aptX LL ne prennent en charge que 44,1 kHz et 48 kHz.
- aptX Adaptive prend en charge 48 kHz, ou 96 kHz si vous le choisissez et que le casque l'annonce.
- BlueCaster choisit l'une des fréquences annoncées par le casque (48 kHz sur Auto, sinon 44,1 kHz) et laisse WASAPI rééchantillonner la capture.
- Vous n'avez pas besoin de modifier les paramètres de son de Windows pour l'aptX.

### Vérifier ce que propose votre casque

1. Connectez-vous au casque.
2. Ouvrez **Diagnostic** et tapez `remote` dans le filtre du journal.

Les mêmes lignes figurent dans les fichiers journaux du dossier des paramètres (`%APPDATA%\BlueCaster\logs\<YYYY-MM-DD>\core.log`). En mode CLI, elles s'affichent dans la console.

{: .note }
Les fichiers journaux ne sont pas masqués. Vérifiez-les avant d'en joindre un à un rapport.

Les lignes de capacités montrent exactement quels codecs le casque propose :

```
remote supports aptX (SEID ..., [...])
remote supports aptX Adaptive (SEID ..., [...])
remote vendor codec 0x........./0x.... (SEID ...) - unsupported
capability discovery complete (LDAC=false aptX HD=false aptX LL=false aptX=true aptX Adaptive=true SBC=true SBC XQ=true AAC=true LHDC V5=false Opus=false Opus 05=false FastStream=false)
```

- `aptX=true` -- l'aptX classique est disponible (même si `aptX Adaptive=true` aussi) ; Auto l'utilise.
- `aptX=false`, `aptX HD=false`, `aptX LL=false` avec `aptX Adaptive=true` -- le casque ne propose que l'aptX Adaptive ; choisissez aptX Adaptive, ou Auto, AAC ou SBC.
- `aptX Adaptive=true [not usable]` -- le casque propose l'aptX Adaptive sans le 48 kHz stéréo dont BlueCaster a besoin.
- `remote vendor codec ... - unsupported` -- un autre codec propriétaire que BlueCaster n'implémente pas.

## Taille max. des paquets média (par appareil) {#max-packet}

**Taille max. des paquets média** fixe la quantité maximale de données audio dans chaque paquet Bluetooth, de 679 à 1679 octets. Les appareils audio qui ont besoin d'une autre valeur peuvent ainsi avoir chacun la leur.

- Réglez-la sur l'écran **Développeur**, un champ par appareil enregistré, ou avec `--max-packet <bytes>` en mode CLI.
- L'écran Développeur s'affiche en mode développeur (**Paramètres > Mode développeur**). La plupart des utilisateurs n'en ont jamais besoin.
- La limite propre à l'appareil audio (MTU) s'applique toujours elle aussi, et BlueCaster utilise la plus petite des deux.
- Les modifications s'appliquent à partir de la connexion suivante.

**1023 (par défaut) est recommandé.**

- 1023 tient dans un paquet de bande de base Bluetooth (3-DH5).
- Des valeurs plus grandes ne réduisent la surcharge que de 1 à 2 %, et chaque paquet perdu fait alors perdre davantage d'audio.
- 679 tient dans un paquet 2-DH5. C'est le minimum accepté par LDAC.

<details markdown="1">
<summary>Versions précédentes</summary>

- La taille des paquets était auparavant un réglage du profil (sous **Avancé**). Un appareil garde la valeur du profil conservé pour lui (voir [Codecs](#codecs)).
- Les profils enregistrés par une v1 antérieure à la 1.1 reprennent la valeur qui était alors définie globalement.

</details>

## Vérifier le flux média (bluecaster_decode) {#verify-stream}

La plupart des casques ne peuvent pas indiquer quel codec est utilisé. Une capture HCI vous permet de vérifier ce que BlueCaster a réellement envoyé.

### Enregistrer une capture {#hci-capture}

- **Diagnostic > Démarrer la capture HCI** / **Arrêter la capture HCI** enregistre un journal de paquets HCI : `hci_<date>_<time>.pklg`, à la racine du dossier des paramètres.
- Ce journal contient la négociation du codec et chaque paquet média envoyé.
- En mode CLI, `--hci-capture <file.pklg>` enregistre toute l'exécution.
- Vous pouvez démarrer une capture avant la connexion ou pendant une diffusion.
- Si vous la démarrez pendant une connexion, BlueCaster écrit d'abord les paquets d'établissement de connexion qu'il a mémorisés (établissement des canaux L2CAP et signalisation AVDTP, y compris la négociation du codec). Le fichier reste ainsi analysable.
- Diagnostic affiche le chemin du fichier pendant l'enregistrement et après son arrêt.

{: .warning }
En LDAC 990 kbps, une capture grossit d'environ 0,5 Go par heure. Ne capturez que le temps nécessaire.

### Vérifier une capture {#check-capture}

Ouvrez la capture dans Wireshark, ou vérifiez-la avec l'outil de développement `bluecaster_decode` (compilé depuis les sources, voir [Compilation](building)) :

```
bluecaster_decode "%APPDATA%\BlueCaster\hci_20260925_120000.pklg" -o C:\temp\check
```

L'outil suit la signalisation AVDTP (SET_CONFIGURATION / RECONFIGURE, et son acceptation par le casque). Il extrait les paquets média envoyés par BlueCaster et les vérifie par rapport à la configuration négociée :

| Codec | Ce qui est vérifié | Sortie |
|:------|:----------------|:-------|
| SBC, SBC XQ, FastStream, AAC, aptX, aptX HD, aptX LL, Opus, Opus 05 | Décodage complet avec les décodeurs de référence ; paramètres des trames par rapport à la configuration ; nombre de trames dans l'en-tête de charge utile média | `<prefix>.<n>.<codec>.wav` à écouter |
| LDAC | En-têtes de trame uniquement (mot de synchronisation, fréquence d'échantillonnage, mode de canal, longueur de trame), nombre de trames, débit. Il n'existe aucun décodeur LDAC open source | Rapport uniquement |
| LHDC V5 | En-têtes de trame uniquement (nombre de trames dans l'en-tête de charge utile média, numéros de séquence), débit. Il n'existe aucun décodeur open source | Rapport uniquement |
| aptX Adaptive | Son propre en-tête RTP (horodatage en nombre d'échantillons, mode de latence) et l'en-tête de paquet du codec uniquement. Il n'existe aucun décodeur open source | Rapport uniquement |

- `bluecaster_decode --le-audio` fait de même pour une capture LE Audio (LC3 sur CIS).
- Pour chaque flux, l'outil signale aussi les trous dans les numéros de séquence RTP, la vitesse d'avancement de l'horodatage RTP, le débit, et le nombre de paquets ACL que le contrôleur Bluetooth a signalés comme terminés.
- La dernière ligne est `RESULT: OK` ou `RESULT: PROBLEMS FOUND` (code de sortie 0 ou 1).

{: .note }
Cela montre ce que BlueCaster a envoyé, et que ces données sont valides pour le codec négocié. Comme un récepteur ne peut décoder que le codec négocié, un son correct dans le casque et un rapport sans erreur montrent de façon solide que le codec est réellement utilisé.

## Qualité de liaison et AFH {#link-quality}

**Diagnostic > Qualité de liaison** affiche ce que BlueCaster envoie pendant la diffusion. L'Accueil et le volet de la zone de notification résument tout cela par Bonne, Moyenne ou Faible, ou par PC occupé quand la liaison est bonne mais que le PC a perdu de l'audio.

- le débit réel
- les paquets envoyés
- les paquets abandonnés avant envoi : ils ont attendu trop longtemps dans la file d'envoi, car la liaison radio ne suivait pas
- l'audio perdu à la capture : le PC a pris du retard
- la file d'envoi
- le temps radio utilisé
- **Signal par rapport à l'idéal** : le RSSI de la connexion, rapporté à la plage de réception idéale (golden receive range) du contrôleur (0 = correct, négatif = trop faible). Ce n'est pas un niveau absolu. En dessous de la plage, il indique en plus le niveau réel maximal possible, en dBm.
- AFH : le nombre de canaux Bluetooth, sur 79, entre lesquels la liaison saute

Windows peut aussi perdre de l'audio avant que BlueCaster ne le reçoive, quand son moteur audio a des ratés (forte charge, ou un autre logiciel audio qui le ralentit). **Copier le diagnostic** compte ces trous, et l'audio perdu, séparément de PC occupé et de la radio. Une coupure comptée là n'est pas due à la liaison.

### Éviter les canaux Wi-Fi {#avoid-wifi}

Le Bluetooth évite automatiquement les canaux encombrés (AFH), mais il ne détecte le Wi-Fi qu'à travers les erreurs. BlueCaster indique donc en plus à son contrôleur quels canaux éviter (classification des canaux AFH par l'hôte), à chaque connexion :

| AFH | Canaux évités |
|:--|:--|
| Auto (par défaut) | Uniquement le canal Wi-Fi 2,4 GHz auquel ce PC est connecté, vérifié de nouveau toutes les 30 secondes pendant la connexion. Rien si le PC n'est pas connecté en Wi-Fi 2,4 GHz (déconnecté, en 5 GHz, ou en filaire). Auto ne lit que le numéro du canal, ce qui ne nécessite aucune autorisation de localisation. Un canal 6 GHz numéroté de 1 à 14 compte comme un canal 2,4 GHz |
| Désactivé | Rien : l'AFH du contrôleur décide seul |
| Manuel, p. ex. `6,11` | Ces canaux Wi-Fi (1 à 14) |

- Auto laisse à l'AFH du contrôleur les réseaux que le PC ne fait que capter. Éviter le canal encombré d'un voisin retire 22 MHz aux sauts de fréquence et peut dégrader la liaison au lieu de l'améliorer. Pour éviter malgré tout un tel canal, saisissez-le en Manuel.
- Au moins 20 canaux Bluetooth restent toujours utilisés.
- Réglez ce choix sur l'écran **Adaptateur**, avec `"afh"` dans `settings.json` (dossier des paramètres), ou avec `--afh` en mode CLI.
- La ligne radio indique quels canaux Wi-Fi sont évités.
- L'efficacité dépend de votre environnement. Mesurez-la avec le test avec récepteur pair.

### L'onglet Radio {#radio-tab}

**Diagnostic > Radio** dessine la carte des canaux que l'adaptateur indique pour la liaison (Read AFH Channel Map). Vous voyez où la liaison rencontre des interférences, même sur un PC sans Wi-Fi.

- Les canaux en rouge sont ceux que l'AFH de l'adaptateur a écartés.
- Quand la plus grande partie d'un canal Wi-Fi est rouge, l'onglet indique ce canal.
- Les canaux que BlueCaster a demandé à l'adaptateur d'éviter (Auto ou Manuel, voir ci-dessus) sont encadrés.

En mode développeur, **Analyser** demande à Windows une nouvelle analyse Wi-Fi et dessine chaque réseau 2,4 GHz au-dessus de la bande, d'autant plus haut que son signal est fort.

- Depuis Windows 11 24H2, cette liste compte comme une donnée de localisation. Windows peut demander l'accès à la position et, si **Autoriser les applications de bureau à accéder à votre position** est désactivé, ne renvoie aucune liste.
- L'analyse ne change pas l'AFH : Auto n'évite toujours que le canal du PC lui-même (voir [plus haut](#avoid-wifi) pourquoi).

### Combiné {#afh-blend}

En mode développeur, **Éviter les canaux Wi-Fi** propose aussi **Combiné**, avec **Légère**, **Moyenne** ou **Forte**. Combiné évite ce qu'Auto évite, plus les canaux Bluetooth où deux indices signalent des interférences :

- Les réseaux Wi-Fi captés à moins de 11 MHz, pris en compte à partir de -90 dBm, et pleinement à -50 dBm.
- La fréquence à laquelle l'adaptateur lui-même a écarté le canal dans ses cartes de canaux récentes.

| Réglage | Canaux toujours utilisés (sur 79) |
|:--------|:-----------------------------------------|
| **Légère** | 56 |
| **Moyenne** | 48 |
| **Forte** | 40 |

- Plus le réglage est strict, plus un canal est vite évité, et moins il reste de canaux toujours utilisés.
- Avec Légère ou Moyenne, un réseau fort ne suffit pas à lui seul si l'adaptateur continue d'utiliser le canal sans problème.
- Tant que Combiné est actif, BlueCaster recherche les réseaux Wi-Fi toutes les 2 minutes. Cette recherche nécessite l'accès à la position, comme **Analyser**. Sans cet accès, seule la carte de l'adaptateur décide.
- Sans le mode développeur, Combiné fonctionne comme Auto.
- Dans `settings.json` et avec `--afh`, les valeurs sont `blend-mild`, `blend-medium` et `blend-strong`.

{: .warning }
Combiné n'a pas encore été mesuré avec de vrais adaptateurs et peut rendre la liaison moins bonne qu'Auto. Comparez-le avec le [test avec récepteur pair](#receiver) avant de le garder.

## Latence {#latency}

Ce que vous entendez est en retard sur le PC de la somme de plusieurs délais. La plus grande part se trouve dans l'appareil audio.

| Où | Délai |
|:------|:------|
| PC : moteur audio | Période de 10 ms |
| PC : encodeur | Passes de 10 ms |
| PC : trames du codec | Les trames propres au codec : les 1024 échantillons de l'AAC font 21 ms, les paquets LDAC environ 5 ms |
| PC : file d'envoi | Reste presque vide sur une bonne liaison (**Diagnostic > Qualité de liaison** l'affiche) |
| Appareil audio | Met le flux en mémoire tampon avant de le lire, pour absorber les coupures radio. Il en met davantage aux débits du LDAC et du LHDC V5 |

La part de l'appareil audio est la même quel que soit l'émetteur de l'audio, y compris un téléphone.

### Délai signalé et synchronisation labiale {#lip-sync}

- Si un appareil prend en charge le Delay Reporting, il indique son délai à BlueCaster une fois le flux configuré, puis à chaque changement.
- **Diagnostic > Qualité de liaison** affiche ce délai sous **Délai de l'appareil (signalé)**, et **Copier le diagnostic** l'inclut. Un appareil sans Delay Reporting affiche un tiret.
- Android utilise ce même rapport pour retarder la vidéo afin qu'elle reste synchronisée avec le son. L'audio Bluetooth intégré à Windows fait de même.
- Avec BlueCaster, les applications jouent le son dans un câble virtuel ou un autre périphérique de sortie, qui ne connaît pas le délai du casque. Un lecteur vidéo affiche donc l'image en avance sur le son, de la valeur de ce délai.
- La plupart des lecteurs peuvent retarder l'audio ou la vidéo d'une valeur fixe (un réglage de décalage ou de retard audio). Réglez-le sur le délai signalé, ou essayez des valeurs jusqu'à ce que la synchronisation labiale soit bonne.
- Pour les jeux, cette solution ne marche pas. Un débit plus bas permet à certains appareils de réduire leur mémoire tampon : LDAC Moyenne ou Basse, un codec aux trames plus petites, aptX Adaptive LL, aptX LL.

### Limite de la file d'envoi {#send-queue-limit}

La **Limite de la file d'envoi** du mode développeur (**Développeur > Réglages des codecs**) limite le temps pendant lequel un paquet peut attendre avant d'être abandonné.

- Cette limite n'ajoute elle-même aucun délai, et sur une bonne liaison, aucun paquet ne s'en approche.
- La limite ne compte que lorsque la radio se bloque. Une limite plus courte échange alors une coupure dans le son contre moins de délai ensuite.

## Test avec récepteur pair (tools/linux_sink) {#receiver}

La vue de qualité de liaison montre ce que BlueCaster envoie. Pour voir ce qui arrive réellement, lancez `tools/linux_sink/bluecaster_sink.py` sur un second PC sous Linux.

- Le récepteur pilote directement l'adaptateur Bluetooth ordinaire de ce PC (l'adaptateur intégré convient ; Bumble via le canal utilisateur HCI).
- Il sert de récepteur A2DP pour tous les codecs, LDAC compris.
- Il mesure chaque paquet média qui arrive et fournit les statistiques sur le réseau.

### En ligne de commande {#receiver-cli}

1. Copiez le dossier `tools/linux_sink` sur le PC Linux. Le dossier seul suffit.
2. Sur le PC Linux, lancez :

   ```bash
   sh setup.sh      # une fois : bibliothèques de décodage, environnement Python (Ubuntu / Debian, Python 3.11+)
   sudo sh run.sh   # démarrer le récepteur (root : il prend l'adaptateur Bluetooth)
   ```

3. Sur le PC Windows, quittez BlueCaster (zone de notification > **Quitter**) et lancez :

   ```bash
   bluecaster-core.exe --cli --remote-sink auto -c ldac --test-tone
   ```

- `--remote-sink auto` trouve le récepteur sur le réseau local, et diffuse vers son adaptateur Bluetooth sauf si `-d` désigne un autre appareil.
- `--remote-sink <host[:port]>` désigne le récepteur au lieu de le rechercher.
- Sans `--test-tone`, le test envoie l'audio du système.
- Les statistiques du récepteur s'affichent toutes les 5 secondes et à la fin :
  - débit
  - paquets perdus et en retard (numéros de séquence RTP)
  - gigue et trous
  - coupures et sauts d'un tampon de lecture modélisé
  - erreurs de flux / de décodage
  - le RSSI au niveau du récepteur, relatif à sa plage de réception idéale : 0 = correct, négatif = trop faible

### Depuis la fenêtre {#receiver-window}

Inutile de quitter quoi que ce soit au préalable : la fenêtre utilise le BlueCaster en cours d'exécution.

1. Avec **Paramètres > Mode développeur** activé, ouvrez **Développeur > Test avec récepteur pair**.
2. Laissez **Récepteur** vide pour trouver le récepteur sur le réseau local, ou saisissez son adresse. **Connecter** se connecte à ses statistiques.
3. Choisissez le codec, ses réglages et la source (**Signal de test** ou **Audio système**). Si nécessaire, réglez le MTU L2CAP et le tampon de lecture que propose le récepteur.
4. Cliquez sur **Démarrer**. Le test vérifie chaque étape et affiche ce que ce PC a envoyé à côté de ce que le récepteur a compté.

### Lire les résultats {#receiver-results}

- Les deux côtés comptent les paquets d'un flux à partir de son premier paquet, ce qui permet de comparer les paquets envoyés et reçus : les deux nombres doivent être égaux.
- Le Bluetooth retransmet les paquets radio perdus à l'intérieur des contrôleurs, et BlueCaster n'abandonne pas un paquet tant que la liaison est active. Une mauvaise liaison radio se traduit donc par des trous, de la gigue et des coupures au niveau du récepteur, plutôt que par des paquets perdus.
- Lorsque la liaison ne suit pas, le côté émetteur abandonne des paquets avant l'envoi.
- Aucun des deux côtés ne voit combien de fois les contrôleurs retransmettent.
- Les transmissions abandonnées de l'adaptateur ne comptent que les paquets qu'il a abandonnés. Elles restent normalement à 0, puisque BlueCaster n'abandonne pas de paquets.

Remarques :

- Tant que l'outil fonctionne, l'adaptateur du récepteur n'est pas disponible pour la pile Bluetooth de ce PC.
- La découverte utilise une diffusion UDP sur le port 51201 : les deux PC doivent donc être sur le même segment réseau. Sinon, saisissez l'adresse.
- Voir `tools/linux_sink/README.md` pour toutes les options et le protocole des statistiques.

## Services et clés d'association {#shared-pairing}

Un appareil enregistré a une étiquette **Services** dans **Périphériques audio**.

- Pour une entrée LE Audio, l'étiquette liste les services GATT que l'appareil avait à sa dernière connexion, sans clés.
- Pour un appareil classique, l'étiquette affiche les clés d'association (en mode développeur uniquement) et la liste des services.

### Clés d'association {#pairing-keys}

En mode développeur, **Clés d'association** vient en premier, replié jusqu'à ce que vous cliquiez dessus. C'est un tableau **Nom** / **Valeur**, comme les services :

| Nom | Valeur |
|:-----|:------|
| **Link Key** | La clé de liaison que BlueCaster garde pour l'appareil, avec son type |
| **Long Term Key (LTK)** | La clé LE de l'appareil, avec sa taille (p. ex. *Taille de clé 16*) |
| **Identity Resolving Key (IRK)** | L'autre clé LE de l'appareil |

D'où viennent les clés LE :

- Les clés LE découlent de la clé de liaison. BlueCaster les demande à l'appareil juste après l'association, ou à la connexion suivante s'il était associé auparavant (une fois par appareil à chaque démarrage du Bluetooth).
- Les deux côtés dérivent la Long Term Key de la clé de liaison (dérivation de clés entre transports), et l'appareil envoie son Identity Resolving Key.
- Seuls les appareils compatibles fournissent les clés LE, et uniquement sur une connexion que BlueCaster dirige (en général une connexion qu'il a ouverte). LE Audio n'a pas besoin d'être activé.
- Une clé que BlueCaster n'a pas affiche **Non disponible**, jamais une valeur inventée.
- S'il manque les clés LE, une ligne sous les clés en donne la raison : pas encore demandées (BlueCaster ne les demande que sur une connexion qu'il ouvre), ou la réponse de l'appareil (ne peut pas les fournir, refus, pas de réponse).

Copier les clés :

- Les clés sont affichées dans l'ordre d'envoi de Bluetooth (octet de poids faible en premier).
- Le bouton de copie à côté d'une clé la copie. Vous pouvez par exemple donner à un autre système du même PC la même association avec le même adaptateur.

{: .warning }
Toute personne qui possède ces clés peut se faire passer pour l'appareil. Ne les partagez pas.

### Services {#services}

- Sous les clés (ou seuls, hors du mode développeur), l'étiquette liste les services que l'appareil propose, sous forme de tableau **Nom** / **GUID**.
- **Nom** est le nom Bluetooth, sinon celui que donne l'appareil, sinon le nom d'un fabricant connu, comme Qualcomm GAIA ou Google Fast Pair. **Service inconnu** s'affiche s'il n'y en a aucun.
- La liste est demandée pendant que l'appareil est connecté. Sinon, c'est la liste de sa dernière connexion qui s'affiche.

### Importer les associations de Windows {#import-pairings}

**Importer les associations de Windows** reprend les clés de liaison que le Bluetooth de Windows a gardées pour un adaptateur avant son passage à WinUSB. Les casques associés à Windows via cet adaptateur se connectent alors à BlueCaster sans nouvelle association.

- Le bouton se trouve à l'étape des appareils de la configuration, pour un adaptateur sous WinUSB. Le bouton s'affiche quand Windows a associé via cet adaptateur un appareil que BlueCaster n'a pas enregistré.
- La liste affiche ces appareils, tous cochés.
- Windows demande l'autorisation d'administrateur, car seul le système peut lire ces clés.
- Les casques importés sont ajoutés aux appareils enregistrés sous les noms que Windows leur connaît, prêts à se connecter.
- Les clés LE d'un appareil (Long Term Key et Identity Resolving Key) sont importées avec sa clé de liaison, pour LE Audio.
- Un appareil pour lequel BlueCaster a déjà une clé garde la sienne. Cet appareil a été associé à BlueCaster plus tard : la clé de Windows est donc la plus ancienne.
- Les clés que Windows a créées avec un autre adaptateur, comme le Bluetooth intégré du PC, ne fonctionnent pas, car une association est liée à l'adresse de l'adaptateur.
- Windows n'enregistre pas le type d'une clé : une clé importée reçoit donc le type 4.
- Un appareil associé dans Windows n'est généralement pas en mode d'association, et la recherche ne l'affiche donc pas. L'importation reprend l'appareil sans mode d'association.
- Si la recherche affiche l'appareil, ou si vous saisissez son adresse, **Ajouter** (**Connecter** dans la configuration) vous avertit d'abord que Windows l'a associé. **Ajouter quand même** l'associe de nouveau comme un nouvel appareil.

## LE Audio (expérimental) {#le-audio}

BlueCaster peut aussi diffuser vers des casques et écouteurs LE Audio (LC3 sur des flux isochrones connectés, BAP unicast). Il prend en charge :

- le volume du casque (VCP)
- les boutons multimédia (MCP)
- les deux écouteurs d'une paire (CSIP)
- un mode faible latence pour les casques gaming (GMAP)

{: .warning }
LE Audio est **expérimental** et se choisit par appareil : seule l'entrée LE Audio d'un appareil l'utilise. LE Audio n'a été testé que sur un adaptateur (MediaTek MT7925), avec des problèmes connus, et avec un émulateur Bluetooth : il peut donc ne pas fonctionner avec le vôtre. Pour l'écoute au quotidien, utilisez l'A2DP classique.

Ce qu'il faut :

- Un adaptateur Bluetooth USB **Bluetooth 5.2 ou plus récent prenant en charge les canaux isochrones (ISO)**, avec WinUSB comme pour A2DP. Un adaptateur sans ISO est refusé avec « adapter does not support LE Audio (no ISO buffers) ».
- Un casque ou des écouteurs compatibles LE Audio (LC3). Certains demandent d'activer d'abord LE Audio dans leur propre application.

Activation :

- LE Audio est désactivé par défaut et n'est pour l'instant disponible qu'en mode développeur.
- En mode développeur, activez **Utiliser LE Audio si disponible (expérimental)** dans **Adaptateur**. L'interrupteur n'apparaît que si l'adaptateur prend en charge LE Audio.
- Le Bluetooth redémarre quand vous modifiez l'interrupteur. Un appareil connecté se reconnecte alors aussitôt, en LE Audio ou par sa connexion classique.

Utilisation :

1. Mettez le casque en mode d'association et lancez la recherche dans **Périphériques audio**.
   - Les appareils LE Audio portent l'étiquette **LE Audio**, et une paire d'écouteurs l'étiquette **Ensemble LE Audio**. Choisissez l'un des deux : BlueCaster trouve l'autre.
   - Un casque qui prend aussi en charge A2DP n'apparaît qu'une fois. **Ajouter** l'enregistre pour les deux, et **Utiliser LE Audio si disponible (expérimental)** détermine lequel se connecte.
   - Si le casque le permet, une association par l'un suffit pour les deux. BlueCaster demande au casque ses clés LE après une association classique.
2. Dans **Codecs**, l'appareil a deux cartes :
   - **LC3** (par défaut) : la meilleure configuration LC3 acceptée par le casque.
   - **LC3 LL** : des trames LC3 plus courtes, avec les casques qui prennent en charge le rôle jeu de GMAP. Les autres casques reçoivent la configuration média dans les deux cas.
   - **...** affiche la fréquence et le débit pendant la lecture.
   - Seuls les périphériques audio et les périphériques virtuels peuvent être capturés.
3. **Source d'entrée**, dans **Périphériques audio**, envoie aussi le micro des écouteurs au PC. La lecture passe alors à la fréquence d'échantillonnage du micro, 32 kHz en général (voir [Périphériques audio](#audio-devices) ; `--headset-mic` en mode CLI).
4. **Inverser gauche et droite**, dans **Périphériques audio**, échange les deux canaux.
5. Pour une paire d'écouteurs, **Un seul écouteur utilisé** définit ce que joue un écouteur pendant que l'autre est dans son boîtier ou hors de portée :
   - les deux canaux mélangés (par défaut)
   - le canal gauche ou droit
   - son propre côté (l'écouteur gauche joue le canal gauche)

Les deux réglages des étapes 4 et 5 s'appliquent pendant la lecture, sans reconnexion.

En mode CLI (`bluecaster-core.exe --cli -h` liste toutes les options LE) :

| Option | Description |
|:-------|:------------|
| `--le-audio -d <adresse>` | Diffuser vers un appareil LE Audio |
| `--le-device <adresse>` | Ajouter un autre appareil du groupe (le second écouteur) |
| `--le-scan` | Lister les appareils LE Audio à proximité |
| `--le-low-latency` / `--le-preset <nom>` | Choisir la configuration |

<details markdown="1">
<summary>Versions précédentes</summary>

- Les versions précédentes utilisaient LC3 LL par défaut et ne l'enregistraient pas quand il était choisi. Un appareil qui utilisait LC3 LL démarre donc maintenant avec LC3.
- Un appareil réglé sur LC3 le garde.

</details>

## Mises à jour {#updates}

BlueCaster consulte les GitHub Releases pour trouver les nouvelles versions, au plus une fois par jour.

- **Paramètres > Rechercher les mises à jour au démarrage** active ou désactive cette vérification.
- **Inclure les préversions dans les mises à jour** propose aussi les versions bêta.
- Lorsqu'une nouvelle version est disponible, une boîte de dialogue résume les nouveautés en quelques lignes, avec un lien vers les notes complètes. Elle propose **Mettre à jour maintenant** (**Ouvrir la page de téléchargement** pour une copie portable) et **Plus tard**.
- **Plus tard** laisse la mise à jour dans les Paramètres jusqu'à la sortie de la version suivante.

Les Paramètres proposent aussi la mise à jour :

| Copie | Bouton | Ce qui se passe |
|:-----|:-------|:-------------|
| Copie installée | **Mettre à jour maintenant** | Télécharge la mise à jour signée. Si un appareil audio est connecté, BlueCaster attend sa déconnexion pour l'installer : une mise à jour ne coupe donc jamais l'audio. BlueCaster se ferme ensuite, installe la nouvelle version et redémarre automatiquement |
| Copie portable (ou version sans signature des mises à jour) | **Ouvrir la page de téléchargement** | Ouvre la page de la version |

En mode développeur, **Développeur > Réglages de l'app > Inclure les versions alpha dans les mises à jour** propose aussi les versions alpha. Les versions alpha sont des builds publiées entre deux bêtas, par exemple avec la prise en charge d'une nouvelle puce, plus fréquentes et moins testées. Hors du mode développeur, elles ne sont pas proposées.

## Dépannage

Pour un son qui se coupe ou saccade, une connexion qui échoue ou un débit plus bas que prévu, voir **[Coupures et problèmes de connexion](wireless)**. Cette page résume les causes trouvées dans les rapports passés et ce qu'il faut vérifier en premier.

### La fenêtre indique que le cœur ne fonctionne pas

La fenêtre a besoin de `bluecaster-core.exe` dans le même dossier, et démarre le cœur automatiquement.

| Message | Solution |
|:--|:--|
| « BlueCaster n'a pas pu démarrer » | Le cœur est absent ou n'a pas pu être démarré. Réinstallez BlueCaster, ou extrayez de nouveau le zip portable |
| « Versions différentes » | Les deux programmes proviennent de versions différentes. Installez la même version des deux (la dernière version publiée le fait) |

### L'attribution ou la restauration du pilote échoue

- « L'invite d'administrateur a été refusée » : le pilote n'a pas été modifié. Cliquez de nouveau sur le bouton et acceptez l'invite.
- « La modification du pilote a échoué » : consultez **Diagnostic > Journal** pour plus de détails.
- « L'adaptateur n'est pas revenu à son pilote précédent » : si l'adaptateur a été configuré avec Zadig, Windows peut choisir de nouveau le paquet de pilote WinUSB de Zadig.
  1. Dans le Gestionnaire de périphériques, désinstallez l'adaptateur (adaptateur > Désinstaller l'appareil) avec « Tenter de supprimer le pilote de cet appareil ».
  2. Débranchez et rebranchez l'adaptateur.
- « Le pilote est restauré, mais Windows n'utilise qu'un adaptateur Bluetooth à la fois » : un autre adaptateur Bluetooth (comme celui intégré au PC) est en service dans Windows. Pour utiliser plutôt celui-ci dans Windows :
  1. Désactivez l'autre adaptateur dans le Gestionnaire de périphériques.
  2. Débranchez et rebranchez celui-ci.
- Un appareil ne se connecte pas dans Windows une fois l'adaptateur revenu à son pilote : supprimez l'appareil dans les paramètres de Windows et associez-le de nouveau. BlueCaster ne donne à Windows que les associations des appareils que Windows avait associés par cet adaptateur, sans leurs clés LE.

### L'adaptateur Bluetooth ne répond pas {#adapter-no-answer}

Si l'adaptateur ne répond pas à HCI Reset après son ouverture, BlueCaster abandonne au bout de 5 secondes et ouvre l'adaptateur une nouvelle fois. Si l'adaptateur ne répond toujours pas, BlueCaster affiche « L'adaptateur Bluetooth ne répond pas ».

1. Débranchez l'adaptateur, puis rebranchez-le.
2. Réessayez, ou cliquez sur **Redémarrer le Bluetooth**.

- Il n'est pas nécessaire de redémarrer BlueCaster : un démarrage échoué libère l'adaptateur, et chaque nouveau démarrage le réinitialise.
- Pour éviter qu'un adaptateur ne reste bloqué, BlueCaster réinitialise ses pipes USB à l'ouverture et envoie HCI Reset à la fermeture.

### Windows ne peut pas lire l'adaptateur Bluetooth {#adapter-hung}

Si BlueCaster s'arrête de façon inattendue pendant que l'adaptateur travaille, la puce de l'adaptateur peut rester bloquée. Windows l'affiche alors dans le Gestionnaire de périphériques comme « Périphérique USB inconnu (échec de la demande de descripteur de périphérique) », et BlueCaster affiche « Windows ne peut pas lire l'adaptateur Bluetooth ».

La puce ne se rétablit qu'après une coupure d'alimentation :

- Un adaptateur USB : débranchez-le et rebranchez-le.
- Un adaptateur intégré : maintenez **Maj** en choisissant **Arrêter**, puis rallumez le PC. Un redémarrage, ou un arrêt avec le Démarrage rapide, laisse la puce alimentée.

### Problèmes d'association après une mise à jour

BlueCaster s'associe en SSP (Just Works) avec **General Bonding**. Les clés de liaison sont enregistrées pour que le casque puisse se reconnecter sans nouvelle association (la v2 lit les clés de liaison de la v1).

Si vous avez associé le casque avec une ancienne version de BlueCaster et qu'il ne se connecte plus :

1. Supprimez l'association BlueCaster sur le casque. Voir le manuel du casque pour effacer la liste d'association.
2. Associez-le de nouveau.

### Délais de connexion dépassés {#connection-timeouts}

- BlueCaster publie des enregistrements SDP (A2DP Source, AVRCP Controller / Target) pour que le casque puisse l'identifier comme source audio.
- Si une tentative de connexion dépasse le délai, la connexion à moitié ouverte est fermée. Vous pouvez simplement réessayer, sans redémarrer BlueCaster.
- Vérifiez que le casque est allumé, à portée et non connecté à un autre appareil.

#### Nouvelles tentatives automatiques {#connection-retries}

- BlueCaster retente automatiquement une connexion échouée, jusqu'à 3 tentatives, lorsque la liaison s'est établie puis n'a rien transmis, ou lorsque le casque n'a pas répondu.
- Si le casque ne reconnaît plus l'association (réinitialisation, ou association avec un autre PC), la clé enregistrée est supprimée et l'association est refaite.

L'erreur indique alors ce qui s'est passé :

| Message | Signification |
|:--|:--|
| L'appareil n'a pas répondu | Éteint, hors de portée ou non connectable (un nouvel appareil : mode d'association) |
| La connexion s'est coupée aussitôt | Conditions radio : réessayez, ou déplacez l'adaptateur / l'appareil |
| L'appareil a mis fin à la connexion | L'appareil n'accepte pas de connexion pour le moment : en cours d'extinction, en charge, ou connecté à un autre appareil |
| Échec de l'authentification, même après une nouvelle association | Mettez l'appareil en mode d'association, ou supprimez son entrée dans la liste d'association, et réessayez |

#### La première connexion {#first-connection}

La première connexion à un casque nécessite le mode d'association. Les suivantes se reconnectent avec la clé de liaison enregistrée.

Si la première connexion échoue alors que le casque est en mode d'association, il est peut-être encore connecté à un téléphone ou à un autre PC, éventuellement via LE Audio :

1. Déconnectez le casque de cet appareil.
2. Désactivez LE Audio dans l'application du casque, si elle le propose.
3. Mettez le casque en mode d'association et reconnectez-vous.

Le journal indique alors l'une de ces lignes :

- `signaling connection failed (0x66)` : refusé pour raison de sécurité. Le casque a gardé la clé d'une association précédente, par exemple avec le Bluetooth Windows de ce PC.
- `(0x67)` : refusé faute de ressources. Le casque est occupé avec un autre appareil.

#### Reconnexion {#reconnecting}

- BlueCaster rétablit automatiquement une connexion perdue, jusqu'à 10 tentatives.
- Si le PC se met en veille pendant la diffusion, BlueCaster se reconnecte à la sortie de veille. Ces tentatives ne sont pas comptées.
- Désactivez **Périphériques audio > Reconnecter automatiquement** si vous faites passer le casque du PC à un téléphone en l'éteignant puis en le rallumant.
  - Une connexion perdue n'est alors pas rétablie, et BlueCaster libère l'adaptateur Bluetooth pour que le casque puisse se connecter au téléphone.
  - Pour reconnecter le casque au PC, cliquez sur **Connecter** dans l'Accueil.
