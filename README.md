# Carnet

**Les relevés de santé de vos patients ou de vos proches, rangés tout seuls sur votre ordinateur, avec leurs courbes.**

Carnet est une appli pour ordinateur (Mac, Windows, Linux). Elle reçoit, chiffrés, les relevés envoyés depuis le téléphone par trois applis libres :

| Appli | Ce qui arrive dans Carnet |
|---|---|
| [Nutrifood](https://github.com/TmzVQS/Nutrifood) | relevé alimentaire PDF ; calories, protéines, glucides, lipides, fibres, sel, poids jour par jour |
| [Moni-vie](https://github.com/TmzVQS/Monivie) | rapport de santé PDF ; sommeil, tension, fréquence cardiaque, poids, activité… |
| [Médifiche](https://github.com/TmzVQS/Medifiche) | fiche de consultation PDF ; mesures (tension, glycémie, température…) et intensité des symptômes |

Pour un **soignant** (diététicien, médecin, kiné…) qui suit plusieurs patients, ou pour **la famille** (vous-même, un enfant, un parent âgé).

<img src="docs/captures/courbes-nutrifood.png" width="100%" alt="Courbes Nutrifood d'une personne : calories et protéines jour par jour, avec l'objectif">

<img src="docs/captures/courbes-min.png" width="49%" alt="Courbes Moni-vie : sommeil et pas"> <img src="docs/captures/documents.png" width="49%" alt="Documents reçus, classés par appli et par date">

<img src="docs/captures/telephone-envoye.png" width="24%" alt="Sur le téléphone : relevé envoyé et rangé"> <img src="docs/captures/telephone-fichier.png" width="24%" alt="Ordinateur injoignable : le fichier chiffré à envoyer">

## Comment ça marche

1. **Ajoutez une personne** dans Carnet (« Max », « Min »…). Chacune a son dossier : `Documents/Carnet/Max/Nutrifood/…`.
2. **Reliez son téléphone, une fois** : Carnet affiche un QR code, que la personne scanne avec l'appareil photo. Le téléphone propose de l'ouvrir avec Nutrifood, Moni-vie ou Médifiche, qui propose ensuite de relier les autres.
3. **Dans l'appli, « Envoyer à Max · Cabinet »** (depuis le relevé ou la fiche) :
   - sur le même Wi-Fi que l'ordinateur, l'envoi arrive tout seul ;
   - sinon, le téléphone prépare un fichier `.carnet` à envoyer par mail ou messagerie. Enregistré dans Téléchargements (ou glissé dans la fenêtre), il est rangé tout seul.
4. Dans Carnet, chaque personne a ses **Courbes** (30 jours, 3 mois, 1 an) et ses **Documents**, par appli et par date.

## Confidentialité

- **Chiffré de bout en bout** : le téléphone chiffre pour cet ordinateur seulement (P-256 + AES-256-GCM). Ni le Wi-Fi, ni la messagerie, ni personne d'autre ne peut lire les envois.
- **Aucun serveur, aucun compte** : rien ne transite par un service en ligne. Carnet ne se connecte à Internet que pour chercher ses mises à jour sur GitHub.
- Les documents rangés sont des fichiers ordinaires : protégez l'ordinateur par un mot de passe et le chiffrement du disque (FileVault, BitLocker).
- « Délier » invalide l'ancien QR code (téléphone perdu ou changé).

Format technique : [docs/FORMAT.md](docs/FORMAT.md).

## Installer

Télécharger la [dernière version](https://github.com/TmzVQS/Carnet/releases/latest) :

- **Mac** (Apple Silicon) : `Carnet-Mac.zip`, à décompresser, puis glisser `Carnet.app` dans Applications. Au premier lancement : clic droit › Ouvrir (appli non signée par Apple).
- **Windows** : `Carnet.exe`.
- **Linux** : `Carnet-x86_64.AppImage`.

Carnet se met à jour tout seul (Réglages › Mises à jour).

## Compiler

```
cd bureau
cargo test
cargo run
```

Publier : `scripts/release.sh x.y.z "notes"` construit sur un Mac les paquets Mac, Windows (mingw) et Linux (zig + podman) et les joint à la release.

## Licence

GPL-3.0
