# ![Console Mode](assets/console-mode-cover.svg)

[English](README.md) · [Português (Brasil)](README.pt-BR.md) · [Español](README.es-ES.md) · [Deutsch](README.de-DE.md) · Français · [Русский](README.ru-RU.md)

**Jouez sur votre téléviseur et retrouvez votre bureau en quittant le jeu.** Transformez votre PC Windows en **console de jeu** en un clic : la TV passe au premier plan, les autres écrans s'éteignent, le son bascule et votre interface de jeu se lance. Quittez le jeu et votre bureau revient tout seul.

[**↓ Stable 1.7.1**](https://github.com/lippdev/consolemode/releases/tag/v1.7.1)　·　[**Essayer la bêta 5**](https://github.com/lippdev/consolemode/releases/tag/v2.0.0-beta.5)　·　[Site officiel](https://filipemoreira.dev/console-mode)

![Windows 10 / 11](https://img.shields.io/badge/Windows-10%20%2F%2011-263745?style=flat-square)
[![GitHub Stars](https://img.shields.io/github/stars/lippdev/consolemode?style=flat-square&color=62efbb&label=Stars)](https://github.com/lippdev/consolemode/stargazers)
[![AGPL-3.0](https://img.shields.io/badge/License-AGPL--3.0-263745?style=flat-square)](LICENSE)
[![Soutenir le projet sur Ko-fi](assets/ko-fi-badge.svg)](https://ko-fi.com/lippdev)

[![Console Mode 2.0 · Voir la démo](assets/console-mode-2-preview.webp)](assets/console-mode-2.mp4?raw=true)

[▶ Voir la démo · 1:26 · 1440p](assets/console-mode-2.mp4?raw=true)

## Nouveautés de la bêta Windows

Dans la bêta 5, appuyez sur **F11** pour activer ou quitter le **plein écran sans bordure**. Vous pouvez aussi choisir le mode dans **Système → Apparence**. L’application mémorise votre choix. Cette version ajoute le japonais, le coréen, le chinois simplifié et traditionnel, des visites guidées et un formulaire de retour.

Épinglez vos jeux Steam récents à l’accueil, changez de fenêtre avec la croix directionnelle et choisissez la sortie audio HDMI du téléviseur même si son écran est désactivé dans Windows.

> Le programme d’installation principal **remplace la version 1.7.1**. Si vous utilisez la bêta principale de la 2.0, mettez-la à jour depuis l’application. Si vous avez installé une préversion en parallèle de la 1.7.1, gardez cette installation pour continuer à utiliser les deux versions.

### Mémoire au repos

Lors des essais en développement, la consommation au repos est passée d’environ 200 Mo en C# à 60 Mo avec Rust et GPUI. Les résultats varient selon le PC.

![Mémoire au repos · C# ≈ 200 MB · Rust + GPUI ≈ 60 MB](assets/idle-ram.svg)

### Projets pour Linux

Windows est la première plateforme visée. Nous souhaitons tester KDE Plasma sous Wayland avec CachyOS. Indiquez vos écrans et manettes dans le ticket [#74](https://github.com/lippdev/consolemode/issues/74).

## Téléchargement

Récupérez la dernière version stable sur **[la page des versions](https://github.com/lippdev/consolemode/releases/latest)** :

- **`ConsoleMode-Setup-x64.exe`** (recommandé) : installation par utilisateur, sans droits administrateur, mises à jour automatiques.
- **`ConsoleMode-Portable-x64.exe`** : un seul exe qui garde ses données à côté de lui.
- Ou avec winget : `winget install lippdev.ConsoleMode`

Envie d'essayer la suite avant tout le monde ? Activez Système → Application → « Recevoir les versions de test (bêta) ».

Windows 10 ou 11, plus [Steam](https://store.steampowered.com/) (Big Picture), [Playnite](https://playnite.link/) ou l'application Xbox. [RTSS](https://www.guru3d.com/files-details/rtss-rivatuner-statistics-server-download.html) est facultatif, pour la limite de FPS et le compteur de FPS.

## Comment ça marche

1. Ouvrez l'application et choisissez l'écran sur lequel vous jouez. Les autres s'éteignent.
2. Appuyez sur **Jouer**, ou utilisez le raccourci en un clic sur le Bureau. La première fois sur un nouvel écran, la TV demande « Voyez-vous cet écran ? » et revient en arrière toute seule si personne ne répond.
3. Quittez Big Picture ou Playnite et tout revient : écrans, son, résolution.

Plutôt canapé ? Avec l'application dans la zone de notification, maintenez votre raccourci manette et elle démarre depuis là.

C'est vous qui choisissez les raccourcis manette : aucun n'est actif au départ, la visite de la première ouverture montre où les choisir (Système → Manette). Un même bouton ne peut pas servir à deux actions.

| Raccourci manette | Action | Suggestion |
|---|---|---|
| Maintenir le raccourci **d'ouverture** | Entrer en mode console depuis la zone de notification | **Home** (Xbox / PS) |
| Maintenir le raccourci **du menu** | Menu par-dessus le jeu : fenêtres ouvertes, explorateur de fichiers, volume, résolution, son, FPS, HDR, sortie | **Select + Y** (Create + △) |
| Maintenir le raccourci **de retour au PC** | Retour au PC | **Start + Select** (Options + Create) |

## Fonctionnalités

- Masquer les autres écrans en les **déconnectant**, avec des **écrans noirs** ou par **DDC/CI**, uniquement avec les API de Windows : aucun outil tiers d'affichage ou de son n'est inclus
- **Résolution et fréquence** par écran, **HDR**, **VRR** et **limite de FPS** (RTSS) pendant que vous jouez
- **Compteur de FPS** par-dessus le jeu (RTSS) sur une carte en trois tailles : FPS seulement, compact (utilisation CPU, GPU et RAM), détaillé (fréquences, température et mémoire du GPU) ou votre propre disposition
- Le son passe sur la TV (ou n'importe quelle sortie) et revient ensuite
- [Allume la TV et la bascule sur l'entrée du PC](docs/GUIDE.fr-FR.md#contrôle-de-la-tv) (Google TV / Android TV par le réseau), et peut exécuter une commande avant de la mettre en veille au retour sur le PC
- Masque les **icônes du bureau** pendant la session si l’option est activée et rétablit leur visibilité précédente au retour sur le PC
- Lance **Steam Big Picture**, **Playnite en plein écran** ou le mode **Xbox**, et réduit Steam dans la zone de notification quand vous revenez au PC
- **Menu de session** par-dessus le jeu : changer de fenêtre ou fermer les fenêtres ouvertes, régler le volume, la résolution, le son, les FPS et le HDR, masquer le pointeur de la souris ou le piloter à la manette, et parcourir vos fichiers avec [ControlFS](https://github.com/nextestudios/ControlFS) et le Web avec [JoyChromium](https://github.com/lippdev/joychromium)
- Une interface façon console, pensée pour la TV, qui marche aussi à la souris et au clavier (plein écran, manettes Xbox et PlayStation, onglets sur LB/RB, un fond d’écran maison ou vos jaquettes Steam en fond), avec une visite guidée à la première ouverture
- Automatisation avec les liens `consolemode://start` / `stop` / `menu` (Stream Deck, scripts) et une [API de contrôle local](docs/GUIDE.fr-FR.md#api-de-contrôle-local)
- Anglais, portugais, espagnol, allemand, français et russe

Les nouveautés de chaque version sont dans le [CHANGELOG.en-US.md](CHANGELOG.en-US.md) (en anglais).

## Plus

- [Guide](docs/GUIDE.fr-FR.md) : modes et restauration, API de contrôle, HDR/VRR/FPS, dépannage
- **Commentaires :** le bouton « Envoyer des commentaires » à côté des Paramètres dans l'application, ou [ce formulaire](https://github.com/lippdev/consolemode/issues/new?template=feedback.yml). Une ⭐ aide d'autres joueurs de canapé à trouver le projet.
- Les versions ne sont pas encore signées numériquement, donc Windows SmartScreen ou un antivirus peut afficher un avertissement au téléchargement ; tout le code source est ici.
- **Aider à traduire :** voir [docs/TRANSLATING.md](docs/TRANSLATING.md) (en anglais).

[GNU Affero General Public License v3.0 uniquement](LICENSE) · [Mentions des logiciels tiers](THIRD_PARTY_NOTICES.md) · [Politique de signature du code](docs/CODE_SIGNING.md)

*Cette page est une traduction du README en anglais. En cas de différence, c'est la version anglaise qui fait foi.*

## Soutenir le projet

Console Mode est gratuit. Si l’application vous simplifie la vie pour jouer sur votre télé et que vous souhaitez m’offrir un café, rendez-vous sur [ko-fi.com/lippdev](https://ko-fi.com/lippdev). Votre soutien m’aide à financer les outils d’IA que j’utilise pour développer l’application.

[![Code QR pour soutenir le projet sur Ko-fi](assets/ko-fi-qr.svg)](https://ko-fi.com/lippdev)

## Historique des étoiles

[![Historique des étoiles](https://api.star-history.com/svg?repos=lippdev/consolemode&type=Date)](https://www.star-history.com/#lippdev/consolemode&Date)
