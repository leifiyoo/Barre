# Confidentialité

Barre est un logiciel de messagerie qui fonctionne sur votre ordinateur. Il n’a pas de comptes utilisateur, vos e-mails ne passent jamais par un serveur à nous et nous ne recevons rien de l’application, sauf si vous acceptez les statistiques anonymes. Cette page décrit en détail ce que l’application et ce site web font des données, qui d’autre intervient et ce que vous pouvez décider vous-même.

Dernière modification le 1er janvier 2027.

## Vos e-mails

Barre se connecte directement aux serveurs de votre fournisseur de messagerie. Il reçoit les e-mails par IMAP et les envoie par SMTP. Ces connexions sont toujours chiffrées, et Barre refuse les serveurs sans chiffrement. Aucun e-mail ne passe jamais par un de nos serveurs.

Barre conserve une copie sur votre ordinateur pour que vous puissiez lire et chercher rapidement. Par défaut, il s’agit des e-mails de la dernière année. Vous pouvez modifier cette durée pour chaque compte. La base de données et les pièces jointes sont chiffrées. Toute personne qui peut utiliser votre ordinateur pendant que votre session est ouverte peut aussi ouvrir Barre, sauf si vous activez le verrouillage de l’application avec une phrase secrète.

Votre fournisseur conserve lui aussi vos e-mails. Sa propre politique de confidentialité s’applique alors. Ce que vous faites dans Barre, par exemple archiver, supprimer ou marquer comme lu, se fait aussi chez le fournisseur.

## Pièces jointes, impression et fichiers enregistrés

Barre affiche lui-même les images, les PDF et les fichiers texte, dans un processus séparé sans accès au réseau. Si vous ouvrez une pièce jointe dans un autre logiciel, Barre place une copie non chiffrée dans son propre dossier. Barre supprime cette copie lorsqu’il est verrouillé, quitté ou redémarré. Les fichiers que vous enregistrez vous-même ou que vous imprimez en PDF ne sont pas chiffrés et restent jusqu’à ce que vous les supprimiez.

## Mots de passe et connexion

Les mots de passe se trouvent dans la base de données chiffrée sur votre ordinateur. La clé de cette base se trouve dans le coffre à mots de passe de votre système : le Gestionnaire d’identification sous Windows, le Trousseau sous macOS, et GNOME Keyring ou KWallet sous Linux. Barre ne montre un mot de passe qu’aux serveurs de messagerie du compte concerné.

Si vous vous connectez avec Google ou Microsoft, cela se passe dans votre navigateur, sur leur page. Barre ne voit jamais ce mot de passe. Il reçoit ce qu’on appelle des jetons et ne les utilise que pour lire, envoyer et classer vos e-mails. Le jeton durable se trouve dans la base de données chiffrée. Si vous retirez le compte, Barre supprime les jetons et signale à Google qu’ils ne sont plus valables. Barre est alors aussi déconnecté sur vos autres ordinateurs. Microsoft ne propose aucun moyen de le faire. Vous pouvez retirer Barre dans les paramètres de votre compte Microsoft.

Pour les données issues des API de Google, Barre respecte la [Google API Services User Data Policy](https://developers.google.com/terms/api-services-user-data-policy), y compris les règles d’utilisation limitée (« Limited Use »).

## Trouver les serveurs

Barre connaît les serveurs de nombreux fournisseurs. S’il ne connaît pas le domaine de votre adresse, il interroge ce domaine et la liste publique de Mozilla sur autoconfig.thunderbird.net. Tous deux apprennent le domaine et votre adresse IP, mais ni votre adresse e-mail ni votre mot de passe.

## Images dans les e-mails

À l’ouverture d’un e-mail, rien n’est chargé depuis Internet. Beaucoup d’e-mails contiennent des images qui se trouvent sur un serveur de l’expéditeur. Si elles sont chargées, l’expéditeur apprend votre adresse IP et le fait que vous avez ouvert l’e-mail. Dans le cas d’une newsletter, il apprend aussi la taille de votre fenêtre et la finesse d’affichage de votre écran. C’est pourquoi Barre demande d’abord. Vous pouvez autoriser les images pour certains expéditeurs ou toujours. Barre n’envoie alors aucun cookie et ne révèle pas de quelle page vous venez.

Les liens ne s’ouvrent dans votre navigateur que si vous cliquez. Barre retire d’abord les ajouts connus qui servent à vous pister. De même, le désabonnement d’une newsletter n’a lieu que si vous cliquez. L’expéditeur apprend alors que vous vous êtes désabonné.

## Logos d’entreprises

Barre n’affiche des logos que pour les expéditeurs vérifiés par votre fournisseur. Beaucoup de logos sont fournis avec Barre, et personne n’est interrogé pour ceux-ci. Barre récupère les autres sur les sites web des entreprises elles-mêmes, environ une fois par mois. Par défaut, il s’agit uniquement d’entreprises connues et d’expéditeurs auxquels vous faites confiance. Le site web voit votre adresse IP et le fait qu’un logiciel de messagerie fait la demande. Il n’apprend ni quels e-mails vous avez, ni votre adresse.

Si vous choisissez les logos pour toutes les entreprises, Barre interroge aussitôt jusqu’à 200 entreprises dont vous avez reçu des e-mails. Sous « Confidentialité », vous pouvez aussi désactiver complètement les logos.

## IA

L’IA est désactivée tant que tu n’as pas toi-même connecté un service. Ensuite aussi, Barre n’envoie quelque chose que lorsque tu cliques, ou pour les résumés que tu actives toi-même :

- Pour un résumé, le texte de l’e-mail, son objet et le nom de l’expéditeur sont envoyés au service. Une question à ce sujet envoie de nouveau les mêmes éléments, avec votre question et les réponses précédentes.
- Pour la rédaction avec l’IA, votre demande, votre texte et l’e-mail auquel vous répondez sont envoyés au service.
- Les résumés dans la liste sont désactivés tant que tu ne les actives pas. Barre envoie alors de lui-même au service les nouveaux e-mails non lus de la boîte de réception et sans les newsletters : le texte, l’objet et le nom de l’expéditeur. Tu choisis combien par jour, ou sans limite. Si vous choisissez « Tout », il envoie tous les e-mails de la boîte de réception, y compris les e-mails lus, anciens et les lettres d'information. Si vous activez les résumés des e-mails ouverts, chaque e-mail que vous ouvrez est envoyé.

Les données vont directement de votre ordinateur au service que vous avez choisi : Anthropic, OpenAI, OpenRouter ou Google. Sa politique de confidentialité et les paramètres de votre compte chez lui s’appliquent. Barre demande à OpenAI de ne pas conserver la réponse. Il demande à OpenRouter de n’utiliser que des entreprises qui ne collectent pas ce qu’elles reçoivent. Avec Ollama, tout reste sur votre ordinateur.

Pour un abonnement Claude, Barre lance le Claude Code installé sur votre ordinateur. Celui-ci ne reçoit de Barre que le texte et ne peut utiliser aucun outil. De lui-même, il communique à Anthropic certaines informations sur votre ordinateur, par exemple la version du système et le nom du dossier dans lequel il s’exécute.

Les clés et les connexions se trouvent dans la base de données chiffrée. Quand vous déconnectez un service, Barre les supprime et signale à ChatGPT que la connexion n’est plus valable. ChatGPT reconnaît Barre sur cet ordinateur grâce à un numéro aléatoire. Ce numéro reste jusqu’à ce que vous réinitialisiez Barre.

## Mises à jour

Barre cherche une nouvelle version quand il démarre, quand vous fermez ou rouvrez la fenêtre, quand il s’arrête et toutes les quatre heures. Pour cela, il interroge GitHub ou le serveur de mise à jour de votre version. Sous Windows, une tâche du programme d’installation peut aussi le faire pendant que Barre est fermé. Vous pouvez décocher cette option dans ce programme. Le serveur voit votre adresse IP et le fait que Barre fait la demande. Barre n’envoie ni numéro de version, ni identifiant vous concernant, ni quoi que ce soit sur vos e-mails.

## Statistiques anonymes

Certaines versions de Barre demandent une fois si vous voulez être compté. Rien n’est envoyé sans votre accord, et vous pouvez le désactiver sous Confidentialité. Barre envoie alors au plus une fois par jour sa version, votre système, sa langue et si c’est votre tout premier signalement, le premier de la semaine ou du mois. Il n’envoie ni identifiant, ni adresse, ni rien sur vos e-mails.

Le signalement arrive dans un petit compteur à nous chez Cloudflare, aux États-Unis. Cloudflare voit votre adresse IP et en déduit le pays. Le compteur ne garde que des totaux, ni l’adresse ni le signalement. [Politique de confidentialité de Cloudflare](https://www.cloudflare.com/privacypolicy/).

## Notifications et orthographe

Une notification montre l’expéditeur, l’objet et le début de l’e-mail. Votre système peut l’afficher sur l’écran de verrouillage. Vous pouvez limiter ou désactiver cela dans les réglages des notifications. Barre retire les notifications lorsqu’il est verrouillé ou quitté.

L’orthographe est vérifiée sur votre ordinateur : par Windows, par macOS ou, sous Linux, par Barre lui-même. Un mot que vous ajoutez est enregistré dans le dictionnaire de votre système et, sous Linux, dans un fichier de Barre. Aucun des deux n’est chiffré.

## Journaux et plantages

Barre tient un journal sur votre ordinateur. Celui-ci ne contient ni contenu d’e-mails, ni adresses, ni mots de passe. Barre n’envoie aucun rapport de plantage.

## Ce site web

Ce site web ne dépose aucun cookie, ne compte pas les visiteurs et ne charge rien d’autres entreprises. Il fournit lui-même ses polices et ses images. Sur la page d’accueil, un petit script lit la langue de votre appareil et ouvre la page correspondante. Il n’enregistre et n’envoie rien.

Le site web est hébergé par GitHub Pages, un service de GitHub, Inc. aux États-Unis. GitHub enregistre l’adresse IP des visiteurs et la conserve pour des raisons de sécurité. Les téléchargements viennent aussi de GitHub. Nous ne voyons pas ces adresses IP. Vous en saurez plus dans la [déclaration de confidentialité de GitHub](https://docs.github.com/fr/site-policy/privacy-policies/github-general-privacy-statement).

Si vous nous écrivez sur GitHub, par exemple dans une issue, votre message est public. Merci de n’y publier ni mots de passe ni e-mails privés.

## Supprimer vos données

Si vous retirez un compte de Barre, ses e-mails et sa connexion disparaissent de cet ordinateur. Si vous réinitialisez Barre, la base de données, tous les fichiers, les clés et les jetons sont supprimés. Dans les deux cas, vos e-mails restent chez le fournisseur. Lors de la désinstallation sous Windows, il vous est demandé si les e-mails doivent aussi être supprimés.

Nous n’avons aucune donnée sur vous provenant de l’application. Il n’y a donc rien que nous puissions vous communiquer, rectifier ou supprimer. Pour les données que détiennent votre fournisseur de messagerie, GitHub ou un service d’IA, veuillez vous adresser à eux.

## Responsabilité

Barre est un logiciel gratuit et open source. Vous le recevez tel quel, sans aucune garantie, expresse ou implicite. Personne ne promet qu’il est exempt d’erreurs ou sûr, qu’il fonctionne toujours ou qu’il convient à un usage particulier. Aucun organisme indépendant n’a vérifié sa sécurité. Il n’existe aucun droit à une assistance, à des corrections d’erreurs, à des mises à jour ou au maintien de Barre ou de ce site web.

Vous utilisez Barre et ce site web exclusivement à vos propres risques. Vous êtes seul responsable des sauvegardes de vos e-mails, de la sécurité de votre ordinateur et de vos mots de passe, et de la vérification qu’un e-mail important a bien été envoyé ou reçu. Ne vous fiez pas uniquement à Barre si une erreur peut causer un dommage.

Dans la mesure permise par la loi, toute responsabilité de l’exploitant et de toutes les personnes qui participent à Barre est exclue, quel qu’en soit le fondement juridique. Cela vaut en particulier pour :

- les e-mails perdus, endommagés, retardés, mal envoyés ou non envoyés, et les données perdues,
- les délais manqués, le manque à gagner, l’interruption du travail et les autres dommages indirects,
- les attaques, les logiciels malveillants, les e-mails falsifiés et les accès par des tiers,
- les réponses fausses ou incomplètes d’une IA et les erreurs dans les guides, les traductions et les autres contenus,
- les pannes, les changements, les coûts et les règles des fournisseurs de messagerie, de GitHub, des services d’IA et d’autres,
- les sites web de tiers vers lesquels Barre ou ce site web renvoient ou auxquels ils se connectent.

Seule subsiste la responsabilité que la loi ne permet pas d’exclure, par exemple en cas de faute intentionnelle, de faute lourde ou d’atteinte à la vie, à l’intégrité physique ou à la santé. Si une partie de cette section n’est pas valable, les autres parties s’appliquent quand même. Les conditions complètes figurent dans les licences [MIT](https://github.com/leifiyoo/Barre/blob/main/LICENSE-MIT) et [Apache-2.0](https://github.com/leifiyoo/Barre/blob/main/LICENSE-APACHE).

## Contact

L’exploitant de ce site web est joignable par e-mail, mais seulement pour des sujets importants : confidentialité, questions juridiques et problèmes de sécurité. Les demandes concernant la confidentialité reçoivent une réponse. Tous les autres messages restent sans réponse. Il n’y a pas d’assistance par e-mail, pas d’aide pour configurer ou utiliser Barre, et pas de réponse à la publicité, aux offres ou aux souhaits.

Si vous écrivez, l’exploitant reçoit votre adresse et votre message. Apple les transmet et les conserve, car l’adresse est hébergée chez iCloud. Ils ne sont utilisés que pour traiter votre demande. L’adresse se trouve tout en bas de cette page.

## Modifications et détails techniques

Si Barre change, cette page change aussi. Toutes les versions précédentes sont publiques sur [GitHub](https://github.com/leifiyoo/Barre/commits/main/docs/privacy.md). Chaque connexion établie par Barre et la façon dont elle est protégée sont décrites, en anglais, dans [security.md](https://github.com/leifiyoo/Barre/blob/main/docs/security.md). Le code source est ouvert, chacun peut le vérifier.
