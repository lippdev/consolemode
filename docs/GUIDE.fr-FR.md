# Guide de Console Mode

Les détails qui ne tiennent pas dans le [README](../README.fr-FR.md).

[English](GUIDE.md) · [Português (Brasil)](GUIDE.pt-BR.md) · [Español](GUIDE.es-ES.md) · [Deutsch](GUIDE.de-DE.md) · Français · [Русский](GUIDE.ru-RU.md)

## Modes et restauration

| Mode | À la sortie |
|------|---------|
| **Steam Big Picture** | Restauration automatique (l'application reste dans la zone de notification) |
| **Playnite en plein écran** | Restauration automatique (l'application reste dans la zone de notification) |
| **Mode Xbox** | Manuelle : utilisez *Restaurer maintenant*, le menu de la zone de notification, ou rouvrez la fenêtre |
| **Application personnalisée** | Restauration automatique quand l'application (ou le processus choisi à surveiller) se ferme |

Si l'application se ferme ou si le PC s'éteint en pleine session, Console Mode restaure à sa prochaine ouverture (aussi à l'ouverture de session Windows, s'il démarre avec Windows) tout ce que la session a changé : écrans, son, RTSS, icônes du bureau et pointeur, et vous le signale.

Vous pouvez aussi restaurer à tout moment depuis la zone de notification (*Restaurer la configuration* / *Afficher la fenêtre*). Avec les écrans noirs, **Échap** retire les rideaux.

Le menu de session propose deux sorties. **Retour au PC** termine la session et remet les écrans, la résolution, le HDR, le son et la limite de FPS comme avant ; l'application reste dans la zone de notification. **Quitter Console Mode** fait la même chose puis ferme l'application : les raccourcis manette ne fonctionnent plus jusqu'à ce que vous la rouvriez. À la première ouverture, le menu propose une visite qui explique chaque option ; pour la revoir plus tard, appuyez sur **Y** (△ sur PlayStation) ou **F1** dans le menu, ou utilisez **Système → Application → Visite du menu de session**.

Le menu fonctionne aussi **hors du mode console**, pour utiliser le PC depuis le canapé sans rien lancer : tant que Console Mode est ouvert (même seulement dans la zone de notification), le raccourci du menu, l'icône de la zone de notification ou `consolemode://menu` l'ouvrent sur l'écran de jeu s'il est allumé, sinon sur l'écran principal. Vous pouvez y changer de fenêtre, régler le volume, la résolution, la sortie audio et le HDR, ouvrir ControlFS et JoyChromium, masquer le pointeur et piloter la souris à la manette. Ce que vous changez reste ainsi jusqu'à ce que vous le changiez de nouveau, car il n'y a pas de session à annuler ; la limite et le compteur de FPS n'apparaissent que pendant une session. Si le raccourci gêne dans un jeu, désactivez **Système → Manette → Menu de session hors du mode console** (l'icône de la zone de notification ouvre toujours le menu).

Le **raccourci de l'affichage des tâches** fait à la manette ce que fait Win + Tab : il ouvre l'affichage des tâches de Windows avec toutes les fenêtres ouvertes, en session ou non. Tant qu'il est ouvert, la croix ou le stick gauche choisit la fenêtre (maintenir répète), **A** l'ouvre et **B** ferme l'affichage ; le raccourci le ferme aussi. Il est activé d'origine sur **Select + X** ; changez-le ou désactivez-le dans **Système → Manette → Raccourci manette pour l'affichage des tâches** (le bouton Xbox seul marche aussi, maintenu, s'il n'est pas le raccourci pour ouvrir Console Mode). Les trois premières fois, un avis montre les boutons avant l'ouverture de l'affichage, car rien n'apparaît par-dessus. Avec une manette Xbox, c'est Windows qui déplace la sélection ; avec une manette PlayStation, que Windows ne comprend pas à cet endroit, c'est Console Mode (désactivez **Naviguer dans l'affichage des tâches avec une manette PlayStation** si vous utilisez DS4Windows ou Steam Input et que les commandes se répètent).

## L'interface

**Dans la version stable**, Console Mode a une seule interface, conçue comme celle d'une console : elle occupe tout l'écran et marche avec une manette Xbox ou PlayStation, la souris ou le clavier (cliquez sur un onglet ou utilisez Page précédente / Page suivante ; Entrée et Échap font office de A et B). À la première ouverture, une visite guidée passe par les onglets, les lanceurs, le bouton Jouer, les écrans, les réglages rapides et les raccourcis manette ; chaque étape avance seule une fois le temps de la lire écoulé (la barre sous la carte montre ce qu'il reste), **A** avance tout de suite, **B** la passe. Pour la revoir : **Système → Application → Tutoriel**. Pendant le chargement, l'application affiche une ouverture avec son logo et un son d'entrée ; n'importe quel bouton la passe, de temps en temps, par surprise, c'est une inspirée de la Xbox 360 ou de la PS4, avec le son de la console ; **Système → Application** choisit un style (ce qui met fin aux surprises), la montre tout de suite et désactive l'ouverture ou seulement son son.

Dans **Système → Manette**, choisissez la disposition des boutons : **Automatique**, **Xbox** ou **PlayStation**. L'aperçu et les libellés des raccourcis suivent ce choix, qui est enregistré à la fermeture de l'application. Seuls les symboles affichés changent ; les entrées de la manette gardent leur correspondance actuelle.

L'onglet **Système** réunit tous les réglages, y compris les raccourcis manette, Playnite, les FPS personnalisés, la disposition du compteur d'IPS, les arguments de l'application personnalisée, le rapport de diagnostic et le dossier de données. Les valeurs sont conservées après un redémarrage de l'application.

Ouvrez l'action de raccourci à configurer, choisissez **Définir** ou **Modifier**, maintenez la combinaison voulue sur une manette, puis relâchez les boutons. **Supprimer** désactive ce raccourci. Pendant la capture, les boutons de la manette ne naviguent pas dans l'interface ; utilisez **Annuler** ou **Échap** pour arrêter la capture. Hors capture, **B** quitte l'éditeur. Les champs d'adresse et de FPS personnalisés acceptent la saisie au clavier.

Au retour de Big Picture, **Réduire Steam dans la zone de notification au retour au PC** ferme la fenêtre du client tout en laissant Steam en marche. Si l'option est désactivée, le client de bureau reste ouvert. Les fenêtres de Steam ne sont pas touchées quand un jeu est en cours ou quand son état ne peut pas être vérifié.

Changer d'écran principal peut amener Windows à mélanger les icônes du bureau. **Remettre les icônes du bureau à leur place** (activé par défaut) enregistre leur position avant la session et les remet en place une fois le bureau restauré. Sans effet si **Réorganiser automatiquement les icônes** est activé sur le bureau, car Windows les place alors lui-même.

**Écarter le pointeur de la souris** (activé par défaut) : quand le lanceur apparaît sur la TV, le pointeur part dans le coin inférieur droit de l'écran de jeu, puis encore quelques secondes plus tard, car Steam le recentre à l'ouverture de Big Picture. Au retour sur le PC, il revient là où il était. Masquer complètement le pointeur reste un choix du menu de session.

**Réveiller le PC avec la manette** permet à l'adaptateur sans fil Xbox, au Bluetooth ou à une manette filaire de sortir le PC de la veille avec le bouton central de la manette. **Activer** demande l'autorisation d'administrateur à Windows et coche *Autoriser ce périphérique à sortir l'ordinateur du mode veille* sur ces périphériques. Un PC éteint ou en veille prolongée ne se réveille pas, et certains PC coupent le Bluetooth pendant la veille. Avec **Entrer à la connexion d'une manette**, le PC se réveille directement en mode console.

Les **profils par jeu** donnent à chaque jeu Steam sa propre résolution, son HDR, sa limite de FPS et sa sortie audio. Pendant que le jeu tourne, ouvrez le menu de la session et choisissez **Profil du jeu → Enregistrer les réglages actuels pour…** : ce qu'utilise l'écran de jeu à ce moment-là est enregistré. La prochaine fois que ce jeu démarre pendant une session, Console Mode applique le profil et, quand le jeu se ferme, l'écran revient à son état précédent. Le jeu est détecté via Steam, qu'il soit lancé depuis Big Picture, Playnite ou l'application Xbox. Les profils enregistrés sont listés dans Système → À l'entrée en mode console → **Profils par jeu**, où vous pouvez les supprimer.

## Visites guidées, langues et avis dans la bêta Windows

Dans **Système → Langue**, choisissez parmi dix langues, dont 日本語, 한국어, 简体中文 et 繁體中文. Chaque variante du chinois dispose de sa propre traduction. Le changement est immédiat. Une mise à jour conserve la langue de votre profil.

**À la première ouverture**, découvrez l’application à votre rythme en neuf étapes. Appuyez sur **A** ou Entrée pour avancer, sur **LB** ou la flèche gauche pour revenir en arrière, et sur **B** ou Échap pour passer la visite. Pour la revoir, sélectionnez **Bienvenue** dans l’accueil et appuyez sur **Y**.

**Après une mise à jour depuis une bêta précédente**, la visite présente sept nouveautés et correctifs. Utilisez la croix directionnelle ou **LB/RB** pour naviguer. La touche **X** permet de passer de la visite au résumé illustré et inversement. Pendant la visite, **Y** vous amène au réglage présenté sans le modifier. Pour recommencer, ouvrez **Système → Mises à jour → Voir les nouveautés** et choisissez **Visite guidée**.

Dans **Système → Apparence → Fenêtre et thème → Mode d’affichage**, choisissez **Fenêtré**, **Fenêtre agrandie** ou **Plein écran sans bordure**. Console Mode enregistre ce choix dans votre profil. **F11** permet de basculer entre le plein écran et le mode précédent sans modifier l’écran de jeu ni sa résolution.

Dans **Système → Avis et soutien**, vous pouvez signaler un problème, proposer une amélioration ou ajouter une étoile au projet.

L’invitation à soutenir le projet sur Ko-fi s’affiche une seule fois par profil, même si vous utilisiez déjà une version bêta. Elle apparaît juste après l’animation de démarrage, avant la visite guidée ou les nouveautés. Appuyez sur **A** ou **B** pour continuer sans ouvrir le navigateur. Pour faire un don, scannez le code QR ou appuyez sur **X**. L’invitation ne revient ni lors des mises à jour ni lorsque vous relancez la visite.

Dans **Soutenir le projet**, sélectionnez **Soutenir sur Ko-fi** pour ouvrir [la page de lippdev](https://ko-fi.com/lippdev) dans votre navigateur. Les dons sont facultatifs.

Choisissez l’un des 12 problèmes courants, décrivez la situation ou faites les deux. Avec une manette, sélectionnez un problème et appuyez sur **A** pour continuer sans clavier. Pour **Autre problème** et les suggestions, saisissez un message de 2 000 caractères maximum. **Entrée** passe à la ligne et **Tab** au champ suivant. Si le texte est trop long pour le lien, choisissez **Copier le texte et continuer**, puis collez-le dans le brouillon sur GitHub.

Le brouillon indique la version de l’application, le numéro de build de Windows s’il est disponible, l’architecture du processeur et la langue. **Inclure les événements récents** est désactivé à chaque nouveau signalement. Si vous activez cette option, l’application ajoute automatiquement jusqu’à cinq codes d’événement avec leur heure, sans chemin, lien ni nom d’appareil.

Vérifiez le contenu avant de poursuivre sur GitHub. Vous pourrez encore modifier ou abandonner le brouillon. Une fois publié, le signalement est public. **Système → À propos → Exporter le diagnostic** copie et enregistre sur votre PC un rapport plus détaillé. Vérifiez ce fichier avant de le partager.

## Automatisation de la session

Allumez le projecteur et choisissez l’écran de jeu dans **Session → Écrans**. Dans **Système → TV → Automatisation**, indiquez une URL de webhook (POST HTTP) ou le chemin complet d’un fichier local de confiance (`.cmd`, `.bat`, `.ps1`, `.exe`) pour le démarrage et la fin. Les boutons de test exécutent les actions immédiatement. Enregistrez un champ vide pour désactiver l’action.

L’attente supplémentaire est désactivée par défaut. Windows dispose de 120 secondes au maximum pour détecter l’écran et appliquer la résolution et la fréquence choisies. Si le pilote refuse le mode, Console Mode réessaie avant d’éteindre les autres écrans. Appuyez sur **B** ou **Échap** pour annuler. L’action de fin ne se lance qu’après la restauration du bureau.

Avec **Fermer aussi le lanceur**, Console Mode demande à la fenêtre plein écran de Playnite qu’il a ouverte de se fermer en fin de session. Une instance déjà ouverte reste active.

Si Windows ne confirme pas la restauration des écrans mais qu’un écran principal est actif, vérifiez la disposition. Console Mode conserve `session-recovery-*.json` et la sauvegarde `.ccd` d’origine dans le dossier de données. Vous pouvez ouvrir une nouvelle session sans supprimer de fichiers.

**Dans la prochaine version préliminaire.** Ouvrez le menu à trois points de Steam, de Playnite ou d’une application personnalisée et choisissez **Définir comme lanceur par défaut**. WakeOn, le raccourci 1 Click et `consolemode://start` utilisent ce choix. Il reste en vigueur si vous ouvrez une autre application manuellement. Si vous supprimez le lanceur par défaut, choisissez-en un autre.

Dans **Session → À la fin**, activez **Réduire dans la zone de notification en fin de session** pour revenir au bureau après une restauration réussie. Cette option est désactivée par défaut. Si la restauration du son, du HDR ou du VRR échoue également, le journal de récupération reste actif. Vérifiez vos appareils et rouvrez Console Mode avant la session suivante.

## API de contrôle local

L’installation principale prend en charge l’API d’origine. L’installation parallèle utilise uniquement `ConsoleMode2Alpha.Control`. Pendant l’attente de `start`, vous pouvez envoyer `status` ou `stop` via une autre connexion.

Les liens `consolemode://` s'envoient sans attendre de réponse. Les outils qui ont besoin d'une réponse (un agent de contrôle à distance qui tourne comme service Windows, un plugin Stream Deck qui indique si le mode console est actif) peuvent utiliser le canal nommé `\\.\pipe\ConsoleMode.Control` tant que l'application tourne : envoyez une ligne JSON, recevez-en une en retour.

```
→ {"cmd":"status"}          // or "start", "stop", "show"
← {"ok":true,"active":true,"restoring":false,"mode":"xboxMode","version":"1.5.0"}
```

`start`, `stop` et `show` font exactement ce que fait le lien `consolemode://` correspondant, puis répondent une fois l'application stabilisée (`ok:false` avec un `error` si le mode console n'a pas démarré ou si la restauration n'a pas abouti). `status` se contente de lire. Seuls l'utilisateur connecté et LocalSystem peuvent se connecter ; rien n'est exposé sur le réseau.

## Extras facultatifs

### HDR

Active le HDR sur l'écran de jeu tant que le mode console est actif. Il est désactivé (ou remis dans son état précédent) à la sortie.

### VRR

Console Mode peut activer ou désactiver le paramètre Windows de fréquence d'actualisation variable (VRR). Pour de meilleurs résultats, activez aussi VRR / G-SYNC / FreeSync dans le **panneau de configuration du GPU** (NVIDIA ou AMD).

### Limite de FPS (RTSS)

Plafonne la fréquence d'images globale pendant le mode console (utile sur une TV 60 Hz). Nécessite RTSS installé et lancé. La limite précédente est rétablie à la sortie.

## Limitations

- Les configurations multi-écrans varient ; sur certaines, la restauration peut demander un second essai depuis la zone de notification
- Le mode Xbox ne détecte pas la fin du plein écran : restaurez manuellement
- La limite de FPS est globale (limitation de RTSS), pas par écran
- La version WinUI 3 nécessite actuellement Windows pour être compilée (`net8.0-windows`)

## Dépannage

### La disposition du bureau n'a pas été restaurée

Ouvrez le menu de la zone de notification et choisissez **Restaurer la configuration**. Si la disposition semble encore incorrecte, choisissez à nouveau **Restaurer la configuration** une fois que Windows a fini d'appliquer le changement d'écrans. Vous pouvez aussi rouvrir la fenêtre depuis la zone de notification et restaurer manuellement.

### Le son est resté sur la sortie précédente

Vérifiez que la sortie cible est branchée et disponible dans Windows avant de lancer le mode console. Pour les sorties HDMI/TV, il peut être nécessaire de rebrancher le câble et de relancer le mode.

### La manette est détectée mais ne fait rien (DualSense / DualShock)

Ouvrez **Système → Raccourci, aide et données → Tester la manette** : la lecture en direct montre ce que Windows reçoit de chaque manette. Si elle reste vide quand vous appuyez sur les boutons, c'est très probablement Steam qui capture la manette (Steam lancé avec la prise en charge PlayStation activée dans Steam Input la transforme en clavier/souris sur le bureau). Fermez Steam, ou désactivez la prise en charge PlayStation dans Steam Input, puis testez à nouveau. Si la lecture n'affiche toujours rien, utilisez **Copier le diagnostic** et collez-le dans le formulaire de commentaires.

### Le HDR ou le VRR n'a pas changé

Vérifiez que l'écran de jeu prend en charge la fonction et que le HDR est activé dans Windows. Pour le VRR, activez aussi G-SYNC ou FreeSync dans le panneau de configuration du GPU si besoin.

## Compiler depuis les sources (Windows)

Voir la section du guide en anglais : [GUIDE.md#build-from-source-windows](GUIDE.md#build-from-source-windows).

*Cette page est une traduction du guide en anglais. En cas de différence, c'est la version anglaise qui fait foi.*
