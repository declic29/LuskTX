//! Lusk Texte : les textes de l'interface que le catalogue partagé (storytold/craft-i18n) ne
//! traduit pas encore en français. Ils ne servent que si le catalogue n'a rien : dès qu'il aura sa
//! propre traduction, c'est elle qui s'affichera. Le vocabulaire suit celui du catalogue
//! (« Volet … », « Suivi des modifications », « Couleur de page »).

/// La traduction française de `s`, quand le catalogue n'en a pas.
pub(super) fn get(s: &str) -> Option<&'static str> {
    Some(match s {
        // Révision
        "Accept All Changes and Stop Tracking" => "Accepter toutes les modifications et arrêter le suivi",
        "Reject All Changes and Stop Tracking" => "Refuser toutes les modifications et arrêter le suivi",
        "Accept and Move to Next" => "Accepter et passer à la suivante",
        "Reject and Move to Next" => "Refuser et passer à la suivante",
        // Fichier et propriétés
        "Advanced Properties…" => "Propriétés avancées…",
        "View and edit the document's custom properties." => "Afficher et modifier les propriétés personnalisées du document.",
        "Close Document" => "Fermer le document",
        // Mode Livre
        "Make This Document a Book" => "Faire de ce document un livre",
        "Open Book View" => "Ouvrir la vue Livre",
        "Book Pane" => "Volet Livre",
        "Book Cover" => "Couverture du livre",
        "Book Information" => "Informations sur le livre",
        "Book Settings" => "Paramètres du livre",
        "Insert Book Element" => "Insérer un élément de livre",
        "Go to Book Element" => "Aller à l’élément du livre",
        "Move Book Element" => "Déplacer l’élément du livre",
        "Rename Book Element" => "Renommer l’élément du livre",
        "Delete Book Element" => "Supprimer l’élément du livre",
        "Quality Check" => "Contrôle qualité",
        "Apply Quality Fixes" => "Appliquer les corrections de qualité",
        "Export Book PDF" => "Exporter le livre en PDF",
        "Export EPUB" => "Exporter en EPUB",
        // Versions
        "Save Version" => "Enregistrer une version",
        "Open Version" => "Ouvrir la version",
        "Delete Version" => "Supprimer la version",
        "Versions" => "Versions",
        // Volets et fenêtres
        "Pane Options" => "Options du volet",
        "Dock Left" => "Ancrer à gauche",
        "Dock Right" => "Ancrer à droite",
        "Float" => "Rendre flottant",
        "Resize Pane" => "Redimensionner le volet",
        "Move Pane: {title}" => "Déplacer le volet : {title}",
        "Styles Pane Position" => "Position du volet Styles",
        "Switch Windows" => "Changer de fenêtre",
        "Switch\nWindows" => "Changer de\nfenêtre",
        "Menu" => "Menu",
        "{name} options" => "Options de {name}",
        // Récupération
        "Recover documents" => "Récupérer des documents",
        "Restore opens an unsaved copy. Your original file stays unchanged." => {
            "Restaurer ouvre une copie non enregistrée. Votre fichier d’origine reste inchangé."
        }
        "Recovery copy" => "Copie de récupération",
        "Untitled draft" => "Brouillon sans titre",
        "Discard…" => "Supprimer…",
        "Continue without restoring" => "Continuer sans restaurer",
        "Recovery is disabled while this document has a password." => {
            "La récupération est désactivée tant que ce document est protégé par un mot de passe."
        }
        "Local recovery is unavailable or still loading." => "La récupération locale est indisponible ou encore en chargement.",
        "No recovery copies." => "Aucune copie de récupération.",
        "Discard recovery copy" => "Supprimer la copie de récupération",
        "Discard the recovery copy of {name}?" => "Supprimer la copie de récupération de « {name} » ?",
        "This cannot be undone. Your original file stays unchanged." => "Cette action est définitive. Votre fichier d’origine reste inchangé.",
        // Exporter
        "Save a copy in another format." => "Enregistrez une copie dans un autre format.",
        // Impression
        "Scale to paper size" => "Ajuster au format du papier",
        "No Scaling" => "Aucune mise à l’échelle",
        "Auto orientation" => "Orientation automatique",
        "Send the document straight to the system print dialog." => "Envoyez le document directement à la boîte de dialogue d’impression du système.",
        // Création et affichage
        "Page color" => "Couleur de page",
        "Reading Page Color" => "Couleur de la page de lecture",
        "Scale Font Sizes" => "Mettre à l’échelle les tailles de police",
        "Separate text with" => "Séparer le texte par",
        // Langues
        "Breton" => "Breton",
        "Spanish (Latin America)" => "Espagnol (Amérique latine)",
        "Spanish (Uruguay)" => "Espagnol (Uruguay)",
        _ => return None,
    })
}
