---
title: Compatible avec
layout: default
parent: Accueil
nav_order: 2.6
---

# Compatible avec
{: .no_toc }

Applications et outils tiers qui fonctionnent avec BlueCaster, tels que leurs auteurs ou leurs utilisateurs nous les ont signalés dans les issues.

{: .warning }
> Ces outils **ne font pas partie de BlueCaster**. Le projet BlueCaster ne les crée pas, ne les teste pas et ne les prend pas en charge. Ils ne figurent ici que parce que quelqu'un a signalé qu'ils fonctionnent avec BlueCaster.
>
> - Nous déclinons toute responsabilité si un outil ne fonctionne pas, cesse de fonctionner après une mise à jour de l'un ou l'autre programme, ou cause un problème quelconque.
> - Consultez la licence et la documentation propres à chaque projet.
> - Signalez d'abord les problèmes d'un outil au projet de cet outil.

## Table des matières
{: .no_toc .text-delta }

1. TOC
{:toc}

## Applications et outils

| Outil | Ce qu'il fait avec BlueCaster | Prérequis | Licence | Signalé par |
|:--|:--|:--|:--|:--|
| [EncoDeck](https://github.com/TIANLI0/EncoDeck) | Contrôle des écouteurs et casques pour OPPO, Sony, HUAWEI, Xiaomi et d'autres ([détails](#encodeck)) | EncoDeck 1.11.0 ou ultérieur | GPL-3.0 | Son auteur, [#194](https://github.com/SeiyaFunaokaJP/BlueCaster/issues/194) |

### EncoDeck

- Contrôle des écouteurs et casques : batterie, contrôle du bruit, EQ et gestes.
- Se connecte au canal nommé du cœur comme second client. EncoDeck peut alors :
  - afficher l'état du flux et le codec,
  - démarrer et arrêter les profils,
  - régler le volume AVRCP,
  - aider à l'attribution de WinUSB.
- Les réglages des écouteurs passent par la liaison Bluetooth de BlueCaster elle-même, grâce au relais RFCOMM.
- Le relais RFCOMM nécessite BlueCaster 2.0.2-beta.10 ou ultérieur. Il n'a été essayé que dans l'émulateur jusqu'ici.

## Ajouter un outil

Vous avez créé ou trouvé un outil qui fonctionne avec BlueCaster ? Dites-le-nous dans une [issue](https://github.com/SeiyaFunaokaJP/BlueCaster/issues) en indiquant :

- son nom et un lien,
- sa licence,
- ce qu'il fait avec BlueCaster,
- les versions que vous avez essayées.

Figurer ici n'est ni une évaluation ni une recommandation.

## Pour les auteurs d'outils

Les outils communiquent avec le cœur par le même canal nommé par utilisateur que la fenêtre de BlueCaster. La page **[Intégration (IPC)](integration)** décrit :

- le protocole,
- les méthodes destinées aux outils,
- le relais RFCOMM,
- les règles de compatibilité (vérification des fonctionnalités, changement de nom du canal en 3.0.0).

{: .note }
Le protocole et le cœur peuvent encore changer d'une version à l'autre.
