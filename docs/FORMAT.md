# Format des envois Carnet

Les applis du téléphone (Nutrifood, Moni-vie, Médifiche) envoient à Carnet un **colis** : un document PDF et/ou des données, chiffrés pour **un seul ordinateur**. Code de référence : `bureau/src/crypto.rs` (ordinateur) et `carnet/Carnet.kt` (identique dans les trois applis).

## Relier un téléphone (QR code)

Carnet affiche, pour chaque personne, un QR code contenant :

```
carnet://lier?v=1&o=<nom de l'ordinateur>&n=<nom de la personne>&id=<identifiant>&t=<jeton>&k=<clé publique>&ip=<adresse>&p=<port>
```

- `k` : clé publique P-256 de l'ordinateur, 65 octets (SEC1 non compressée), base64url sans `=`.
- `id`, `t` : identifiant et jeton secret de la personne. Le jeton prouve que l'envoi vient d'un téléphone relié ; « Délier » le change.
- `ip`, `p` : pour l'envoi direct sur le Wi-Fi (facultatifs).

Les trois applis déclarent ce lien (`android.intent.action.VIEW`, schéma `carnet`, hôte `lier`) : l'appareil photo propose d'ouvrir le lien avec l'une d'elles, qui propose ensuite de relier les autres.

## Colis (fichier `.carnet`)

```
"CARNET01" (8 octets) | clé publique éphémère P-256 (65 octets) | IV (12 octets) | AES-256-GCM(contenu) + tag (16 octets)
```

- Secret partagé : ECDH (P-256) entre la clé éphémère et la clé de l'ordinateur (coordonnée x, 32 octets).
- Clé AES : HKDF-SHA256(secret, sel = clé éphémère ‖ clé de l'ordinateur, info = `carnet 1`), 32 octets.
- Contenu : longueur de l'en-tête (4 octets, gros-boutiste) | en-tête JSON | fichiers mis bout à bout.

En-tête :

```json
{"v":1,"personne":"<id>","jeton":"<t>","appli":"Nutrifood","titre":"Relevé du 1er au 7 décembre 2026",
 "envoye":"2026-12-08T12:00:00","du":"2026-12-01","au":"2026-12-07",
 "fichiers":[{"nom":"releve.pdf","taille":51234,"donnees":false},{"nom":"donnees.json","taille":1830,"donnees":true}]}
```

## Données (courbes)

```json
{"v":1,"series":[{"id":"kcal","nom":"Calories","unite":"kcal","decimales":0,"dessin":"barres","objectif":2000,
  "points":{"2026-12-01":1850,"2026-12-02":2100}}]}
```

`dessin` : `barres` (une quantité par jour) ou `courbe` (une évolution : poids, tension). Carnet fusionne les envois dans `<Personne>/<Appli>/donnees.json` : les valeurs reçues remplacent les anciennes, et un jour de la période `du`–`au` sans valeur est effacé.

## Envoi sur le Wi-Fi

Connexion TCP au port de Carnet (47480 par défaut) :

```
téléphone → longueur (4 octets, gros-boutiste) | colis
ordinateur → {"ok":true,"message":"rangé dans Max / Nutrifood"}\n   (ou "ok":false et la raison)
```

Le colis étant chiffré de bout en bout, le transport n'ajoute pas de chiffrement. Si l'ordinateur ne répond pas, le téléphone prépare le fichier `.carnet` à envoyer par mail ou messagerie ; Carnet le range quand il arrive dans Téléchargements, quand on le glisse dans sa fenêtre, ou quand on l'ouvre avec Carnet (Windows, Linux).
