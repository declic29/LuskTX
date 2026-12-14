//! Lusk Texte : règles de grammaire française, au-delà des mots répétés et des espaces
//! ([`super::grammar`]).
//!
//! Le dictionnaire (Dicollecte, converti pour ce lecteur) ne dit pas la nature des mots : ses
//! drapeaux ont été renommés. Les règles la déduisent donc des formes que le dictionnaire connaît.
//! Un verbe du 1er groupe est un mot dont l'infinitif en `-er`, la forme en `-ez` et celle en `-ons`
//! existent ; un nom ou un adjectif au singulier est d'ordinaire une entrée du dictionnaire
//! (`chat`, `fils`, `temps`), alors que ses autres formes (`chats`, `mange`) en sont tirées.
//!
//! Chaque règle préfère se taire plutôt que se tromper : une fausse alerte sur un texte juste
//! agace plus qu'une faute laissée passer. Elles ne portent que sur des mots voisins, sans
//! ponctuation entre eux, et ne connaissent pas le genre des mots (le dictionnaire ne le dit pas).
//!
//! - conjugaison après un pronom sujet (`je test` → `je teste`, `ils mange` → `ils mangent`) ;
//! - participe passé après `avoir` (`j'ai manger` → `j'ai mangé`), et après `être` pour les verbes
//!   de mouvement (`il est aller` → `il est allé`) ;
//! - infinitif après `pour` et les verbes `aller`, `pouvoir`, `devoir`, `vouloir`, `savoir`,
//!   `falloir` (`je vais mangé` → `je vais manger`) ;
//! - homophones : a/à, ça/sa, ce/se, s'est/c'est/ses/ces, on/ont, son/sont, peu/peut/peux,
//!   quand/quant, s'en/sans, n'y/ni, où/ou, et/est ;
//! - accord en nombre juste après un déterminant (`les chat` → `les chats`, `la maisons` → `la maison`).

use crate::affix::AffixDict;
use crate::{Issue, IssueKind, ProofLang};

/// Un mot du texte : sa place, et sa forme en minuscules avec l'apostrophe droite.
struct Tok {
    start: usize,
    end: usize,
    w: String,
    /// Commence par une majuscule.
    cap: bool,
    /// Rien ne le sépare du mot précédent que des espaces (ou une élision : `j'` + `ai`).
    joined: bool,
    /// Premier mot d'une phrase (début du texte, ou après `.`, `!`, `?`, `…`).
    sentence_start: bool,
}

/// Les élisions séparées du mot qui suit (`j'ai` → `j'` + `ai`).
const ELIDED: &[&str] = &["l'", "d'", "j'", "m'", "t'", "s'", "n'", "c'", "qu'", "jusqu'", "lorsqu'", "puisqu'", "quoiqu'"];

/// Pronoms et particules qui peuvent se glisser entre le sujet et son verbe.
const CLITICS: &[&str] = &["ne", "n'", "me", "m'", "te", "t'", "se", "s'", "le", "la", "l'", "les", "lui", "leur", "y", "en", "nous", "vous"];

/// Adverbes qui peuvent se glisser entre l'auxiliaire et le participe (`j'ai bien mangé`).
const ADVERBS: &[&str] = &[
    "pas",
    "plus",
    "jamais",
    "bien",
    "déjà",
    "tout",
    "rien",
    "trop",
    "beaucoup",
    "mal",
    "encore",
    "toujours",
    "vraiment",
    "souvent",
    "peu",
    "point",
    "guère",
    "aussi",
    "enfin",
    "presque",
    "juste",
    "longtemps",
    "assez",
    "tant",
];

const AVOIR: &[&str] = &[
    "ai", "as", "a", "avons", "avez", "ont", "avais", "avait", "avions", "aviez", "avaient", "aurai", "auras", "aura", "aurons", "aurez", "auront",
    "aurais", "aurait", "aurions", "auriez", "auraient", "eus", "eut", "eûmes", "eurent", "aie", "aies", "ait", "ayons", "ayez", "aient", "eusse",
    "eût",
];

const ETRE: &[&str] = &[
    "suis", "es", "est", "sommes", "êtes", "sont", "étais", "était", "étions", "étiez", "étaient", "serai", "seras", "sera", "serons", "serez",
    "seront", "serais", "serait", "serions", "seriez", "seraient", "fus", "fut", "fûmes", "furent", "sois", "soit", "soyons", "soyez", "soient",
    "fût",
];

/// Les verbes du 1er groupe qui se conjuguent avec `être` (seuls vérifiés après `être` : ailleurs,
/// `il est fier`, `il est boulanger` sont justes).
const ETRE_VERBS: &[&str] =
    &["aller", "arriver", "entrer", "rentrer", "tomber", "rester", "retourner", "monter", "passer", "décéder", "retomber", "remonter"];

/// Après eux, le verbe se met à l'infinitif (`je vais manger`, `pour manger`).
const BEFORE_INFINITIVE: &[&str] = &[
    "pour", "vais", "vas", "va", "allons", "allez", "vont", "allait", "allais", "allaient", "irai", "ira", "iront", "peux", "peut", "pouvons",
    "pouvez", "peuvent", "pouvait", "pouvais", "pourrait", "pourrais", "pourra", "dois", "doit", "devons", "devez", "doivent", "devait", "devrait",
    "devrais", "veux", "veut", "voulons", "voulez", "veulent", "voulait", "voudrait", "voudrais", "sais", "sait", "savons", "savez", "savent",
    "faut", "fallait", "faudrait", "faudra",
];

/// Formes de verbes irréguliers qui ressemblent au radical d'un verbe du 1er groupe (`il faut`
/// et `fauter`, `il part` et `parter`) : jamais corrigées après un pronom.
const IRREGULAR: &[&str] = &[
    "faut",
    "vaut",
    "sait",
    "peut",
    "veut",
    "doit",
    "dit",
    "fait",
    "met",
    "bat",
    "part",
    "sort",
    "sent",
    "ment",
    "vit",
    "suit",
    "plaît",
    "naît",
    "rit",
    "court",
    "dort",
    "vient",
    "tient",
    "prend",
    "rend",
    "vend",
    "perd",
    "mord",
    "tord",
    "fond",
    "pond",
    "répond",
    "entend",
    "attend",
    "descend",
    "coud",
    "résout",
    "boit",
    "croit",
    "voit",
    "lit",
    "conduit",
    "écrit",
    "joint",
    "peint",
    "craint",
    "plaint",
    "sert",
    "ont",
    "sont",
    "vont",
    "font",
    "est",
    "nait",
    "plait",
    "suffit",
    "finit",
    "choisit",
    "fuit",
    "luit",
    "cuit",
    "nuit",
    "rompt",
    "vainc",
    "clôt",
    "meurt",
    "acquiert",
    "conquiert",
    "bout",
    "fout",
    "pourvoit",
];

/// Déterminants pluriels : le nom qui les suit est au pluriel.
const PLURAL_DET: &[&str] = &[
    "les",
    "des",
    "ces",
    "mes",
    "tes",
    "ses",
    "nos",
    "vos",
    "leurs",
    "aux",
    "plusieurs",
    "quelques",
    "certains",
    "certaines",
    "deux",
    "trois",
    "quatre",
    "cinq",
    "six",
    "huit",
    "dix",
    "différents",
    "différentes",
    "divers",
    "diverses",
];

/// Déterminants singuliers.
const SINGULAR_DET: &[&str] = &["le", "la", "l'", "un", "une", "mon", "ton", "son", "ma", "ta", "sa", "cet", "cette", "chaque", "du", "au"];

/// Mots qui ne prennent pas de marque du pluriel après un déterminant (adverbes, nombres…).
const NO_PLURAL: &[&str] = &[
    "plus", "moins", "très", "bien", "mieux", "ne", "pas", "y", "en", "leur", "lui", "cent", "mille", "vingt", "tout", "trop", "peu", "fort", "tous",
    "même", "uns", "unes", "autres", "seuls", "mêmes", "ci", "là", "recto", "verso", "être", "avoir", "par", "pour", "sur", "sous", "dans", "avec",
    "sans", "entre", "vers", "chez", "contre", "après", "avant", "depuis", "pendant", "au", "du", "de", "à", "et", "ou", "mais", "que", "qui",
    "dont",
];

/// Devant un infinitif, `le`, `la`, `les` sont des pronoms : `tous les lire`, `après les avoir`.
const BEFORE_PRONOUN_INFINITIVE: &[&str] = &["pour", "de", "à", "sans", "par", "après", "tous", "toutes", "en", "afin"];

/// Sujets après lesquels un déterminant `le`, `la`, `les` est en fait un pronom (`tu les manges`).
const BEFORE_PRONOUN: &[&str] =
    &["je", "j'", "tu", "il", "elle", "on", "nous", "vous", "ils", "elles", "ne", "n'", "me", "m'", "te", "t'", "se", "s'", "qui", "ça", "cela", "y"];

fn straight_lower(w: &str) -> String {
    w.chars().map(|c| if c == '’' || c == 'ʼ' { '\'' } else { c }).flat_map(char::to_lowercase).collect()
}

/// Les mots de `text`, élisions séparées.
fn tokens(text: &str) -> Vec<Tok> {
    let mut out: Vec<Tok> = Vec::new();
    let mut prev_end = 0usize;
    for (a, b) in crate::words(text) {
        let Some(word) = text.get(a..b) else { continue };
        let gap = text.get(prev_end..a).unwrap_or("");
        let joined = !out.is_empty() && gap.chars().all(|c| c.is_whitespace());
        let sentence_start = out.is_empty() || gap.contains(['.', '!', '?', '…']);
        let lower = straight_lower(word);
        // `j'ai` → `j'` + `ai` (pas `aujourd'hui`, ni `prud'homme`).
        let split = ELIDED.iter().find(|e| lower.starts_with(*e) && lower.len() > e.len()).map(|e| e.len());
        let push = |out: &mut Vec<Tok>, s: usize, e: usize, w: String, joined: bool, sentence_start: bool| {
            let cap = text.get(s..e).and_then(|t| t.chars().next()).is_some_and(char::is_uppercase);
            out.push(Tok { start: s, end: e, w, cap, joined, sentence_start });
        };
        match split {
            Some(n) => {
                // L'apostrophe typographique fait 3 octets dans le texte, 1 dans `lower`.
                let cut = word.char_indices().nth(lower.get(..n).map_or(0, |p| p.chars().count())).map_or(word.len(), |(i, _)| i);
                push(&mut out, a, a + cut, lower.get(..n).unwrap_or("").to_string(), joined, sentence_start);
                push(&mut out, a + cut, b, lower.get(n..).unwrap_or("").to_string(), true, false);
            }
            None => push(&mut out, a, b, lower, joined, sentence_start),
        }
        prev_end = b;
    }
    out
}

/// Les mots et le dictionnaire qui servent aux règles.
struct Ctx<'a> {
    toks: Vec<Tok>,
    d: &'a AffixDict,
}

impl Ctx<'_> {
    fn w(&self, i: usize) -> &str {
        self.toks.get(i).map_or("", |t| t.w.as_str())
    }

    /// Le mot `i` suit le mot `i - 1` sans ponctuation entre eux.
    fn joined(&self, i: usize) -> bool {
        i > 0 && self.toks.get(i).is_some_and(|t| t.joined)
    }

    /// Le dictionnaire connaît ce mot (en minuscules).
    fn ok(&self, w: &str) -> bool {
        !w.is_empty() && self.d.check(w)
    }

    /// Le mot est une entrée du dictionnaire (un singulier, un masculin, un infinitif), pas une
    /// forme qui en est tirée.
    fn is_stem(&self, w: &str) -> bool {
        self.d.stems_with_prefix(w).take(4).any(|s| s == w)
    }

    /// `stem` est le radical d'un verbe du 1er groupe (`mang` : `manger`, `mangez`, `mangeons`).
    fn verb1(&self, stem: &str) -> bool {
        if stem.chars().count() < 2 {
            return false;
        }
        let ons = if stem.ends_with('g') {
            format!("{stem}eons")
        } else if let Some(root) = stem.strip_suffix('c') {
            format!("{root}çons")
        } else {
            format!("{stem}ons")
        };
        self.ok(&format!("{stem}er")) && self.ok(&format!("{stem}ez")) && self.ok(&ons)
    }

    /// Un mot simple : que des lettres (ni apostrophe, ni trait d'union, ni chiffre).
    fn plain(&self, i: usize) -> bool {
        self.toks.get(i).is_some_and(|t| t.w.chars().count() >= 2 && t.w.chars().all(char::is_alphabetic))
    }

    /// Une faute sur les mots `from..=to`, avec la correction de leur texte.
    fn issue(&self, from: usize, to: usize, message: String, fix: &str) -> Option<Issue> {
        let (a, b) = (self.toks.get(from)?, self.toks.get(to)?);
        let fix = if a.cap { crate::affix::capitalize(fix) } else { fix.to_string() };
        Some(Issue { start: a.start, end: b.end, kind: IssueKind::Grammar, message, suggestions: vec![fix], lang: ProofLang::Fr })
    }

    /// La correction d'un seul mot.
    fn fix_word(&self, i: usize, message: String, fix: String) -> Option<Issue> {
        self.issue(i, i, message, &fix)
    }

    /// Après les pronoms placés avant le verbe (`je ne le`), l'indice du verbe.
    fn skip_clitics(&self, mut i: usize) -> Option<usize> {
        for _ in 0..4 {
            if self.joined(i) && CLITICS.contains(&self.w(i)) {
                i += 1;
            } else {
                break;
            }
        }
        (i < self.toks.len() && self.joined(i)).then_some(i)
    }
}

pub(super) fn check(text: &str, d: &AffixDict, out: &mut Vec<Issue>) {
    if d.is_empty() {
        return;
    }
    let cx = Ctx { toks: tokens(text), d };
    let mut found: Vec<Issue> = Vec::new();
    for i in 0..cx.toks.len() {
        found.extend(conjugation(&cx, i));
        found.extend(participle(&cx, i));
        found.extend(infinitive(&cx, i));
        found.extend(homophones(&cx, i));
        found.extend(agreement(&cx, i));
    }
    // Une seule remarque par mot : la première trouvée.
    found.sort_by_key(|f| (f.start, f.end));
    for f in found {
        if !out.iter().any(|o| o.start < f.end && f.start < o.end) {
            out.push(f);
        }
    }
}

/// Le verbe qui suit un pronom sujet n'a pas la terminaison de sa personne.
fn conjugation(cx: &Ctx, i: usize) -> Option<Issue> {
    let subject = cx.w(i);
    if !matches!(subject, "je" | "tu" | "il" | "elle" | "on" | "ils" | "elles" | "vous") {
        return None;
    }
    let prev = if i > 0 && cx.joined(i) { cx.w(i - 1) } else { "" };
    // `il s'est tu`, `il a tu` : `tu` participe de taire ; `avec elle`, `pour elles` : complément.
    if subject == "tu" && (AVOIR.contains(&prev) || ETRE.contains(&prev)) {
        return None;
    }
    // `vous` sujet en tête de proposition seulement (sinon `il vous parle`).
    if subject == "vous" && cx.joined(i) && !matches!(prev, "et" | "mais" | "ou" | "donc" | "or" | "puis" | "si" | "quand" | "que" | "qu'") {
        return None;
    }
    // `avec elle`, `pour elles` : un complément, pas un sujet.
    if matches!(subject, "elle" | "elles")
        && matches!(prev, "avec" | "pour" | "sans" | "chez" | "contre" | "entre" | "sur" | "sous" | "vers" | "de" | "à" | "par" | "comme" | "selon")
    {
        return None;
    }
    // `ils on raison` : `on` mis pour `ont` (voir les homophones).
    if subject == "on" && matches!(prev, "ils" | "elles") {
        return None;
    }
    let v = cx.skip_clitics(i + 1)?;
    if !cx.plain(v) {
        return None;
    }
    let x = cx.w(v);
    // `ils son`, `il ce`, `il peu` : des homophones, que la règle suivante corrige.
    if matches!(x, "on" | "son" | "ce" | "ces" | "ses" | "sa" | "peu" | "sans" | "et" | "ni") {
        return None;
    }
    let n = x.len();
    let stem_of = |suffix: &str| x.strip_suffix(suffix).filter(|s| cx.verb1(s)).map(str::to_string);
    let message = |good: &str| format!("Conjugaison : avec « {subject} », le verbe s'écrit « {good} ».");
    let fix = |good: String| cx.fix_word(v, message(&good), good);
    // Le radical d'un verbe du 1er groupe écrit sans terminaison (`test`, `travail`).
    let bare = || -> Option<String> {
        if x.ends_with(['e', 's', 'x', 'é', 'i', 'a', 'u']) || n < 3 || IRREGULAR.contains(&x) {
            return None;
        }
        // `il agit`, `il finit` (2e groupe : `agissons`) ; `il prend` : une forme d'un autre verbe.
        if x.ends_with(['t', 'd']) && (!cx.is_stem(x) || cx.ok(&format!("{}ssons", &x[..x.len() - 1]))) {
            return None;
        }
        if cx.verb1(x) {
            return Some(x.to_string());
        }
        let doubled = format!("{x}{}", x.chars().last()?);
        cx.verb1(&doubled).then_some(doubled)
    };
    match subject {
        "je" => {
            if let Some(s) = bare() {
                return fix(format!("{s}e"));
            }
            if let Some(s) = stem_of("es").or_else(|| stem_of("ent")) {
                return fix(format!("{s}e"));
            }
        }
        "tu" => {
            if let Some(s) = bare() {
                return fix(format!("{s}es"));
            }
            if x.ends_with('e')
                && !x.ends_with("ée")
                && let Some(s) = stem_of("e")
            {
                return fix(format!("{s}es"));
            }
            if let Some(s) = stem_of("ent") {
                return fix(format!("{s}es"));
            }
        }
        "il" | "elle" | "on" => {
            if let Some(s) = bare() {
                return fix(format!("{s}e"));
            }
            if let Some(s) = stem_of("es").or_else(|| stem_of("ent")) {
                return fix(format!("{s}e"));
            }
        }
        "ils" | "elles" => {
            if let Some(s) = bare() {
                return fix(format!("{s}ent"));
            }
            if x.ends_with('e')
                && !x.ends_with("ée")
                && let Some(s) = stem_of("e")
            {
                return fix(format!("{s}ent"));
            }
            if let Some(s) = stem_of("es") {
                return fix(format!("{s}ent"));
            }
        }
        "vous" => {
            // `vous mangé` → `vous mangez` (pas `vous manger` : `pour vous parler` est juste).
            if v == i + 1
                && let Some(s) = stem_of("é")
            {
                return fix(format!("{s}ez"));
            }
        }
        _ => {}
    }
    None
}

/// Après `avoir` (et `être` pour les verbes de mouvement), un infinitif au lieu du participe.
fn participle(cx: &Ctx, i: usize) -> Option<Issue> {
    let aux = cx.w(i);
    let avoir = AVOIR.contains(&aux);
    let etre = ETRE.contains(&aux);
    if !avoir && !etre {
        return None;
    }
    let prev = if i > 0 && cx.joined(i) { cx.w(i - 1) } else { "" };
    // `c'est manger`, `l'est`, `il y a`, `qui a été`…
    if matches!(prev, "c'" | "l'" | "ce") {
        return None;
    }
    let mut v = i + 1;
    while v < cx.toks.len() && cx.joined(v) && ADVERBS.contains(&cx.w(v)) && v < i + 3 {
        v += 1;
    }
    if !cx.joined(v) || !cx.plain(v) {
        return None;
    }
    let x = cx.w(v);
    let stem = x.strip_suffix("er")?;
    if !cx.verb1(stem) || (etre && !ETRE_VERBS.contains(&x)) {
        return None;
    }
    let good = format!("{stem}é");
    if !cx.ok(&good) {
        return None;
    }
    let word = if avoir { "avoir" } else { "être" };
    cx.fix_word(v, format!("Après l'auxiliaire « {word} », on écrit le participe passé : « {good} »."), good)
}

/// Après `pour` ou un verbe comme `aller`, `pouvoir`, un participe ou une forme en `-ez` au lieu
/// de l'infinitif.
fn infinitive(cx: &Ctx, i: usize) -> Option<Issue> {
    let head = cx.w(i);
    if !BEFORE_INFINITIVE.contains(&head) {
        return None;
    }
    let mut v = i + 1;
    while v < cx.toks.len()
        && cx.joined(v)
        && (CLITICS.contains(&cx.w(v)) || matches!(cx.w(v), "pas" | "plus" | "jamais" | "bien" | "tout" | "rien"))
        && v < i + 4
    {
        v += 1;
    }
    if !cx.joined(v) || !cx.plain(v) {
        return None;
    }
    let x = cx.w(v);
    let stem = x.strip_suffix('é').or_else(|| x.strip_suffix("ez"))?;
    if !cx.verb1(stem) {
        return None;
    }
    // `pour` suivi d'un nom (`pour mémoire`) : seulement les formes verbales sans autre emploi.
    if head == "pour" && cx.is_stem(x) {
        return None;
    }
    let good = format!("{stem}er");
    cx.fix_word(v, format!("Après « {head} », le verbe se met à l'infinitif : « {good} »."), good)
}

/// Les homophones les plus courants.
fn homophones(cx: &Ctx, i: usize) -> Option<Issue> {
    homophones_of_verbs(cx, i).or_else(|| homophones_of_words(cx, i))
}

/// a/à, s'est/ses/ces/c'est, et la préposition `à` des locutions.
fn homophones_of_verbs(cx: &Ctx, i: usize) -> Option<Issue> {
    let w = cx.w(i);
    let next = |k: usize| if cx.joined(i + k) { cx.w(i + k) } else { "" };
    let prev = if i > 0 && cx.joined(i) { cx.w(i - 1) } else { "" };
    let n1 = next(1);
    let subject3 = |s: &str| matches!(s, "il" | "elle" | "on");
    match w {
        // `il à` → `il a`
        "à" if matches!(prev, "il" | "elle" | "on" | "y") => cx.fix_word(i, "Confusion : ici, « a » est le verbe avoir (il a).".into(), "a".into()),
        // `a cause de` → `à cause de`
        "a" if !matches!(prev, "il" | "elle" | "on" | "qui" | "y" | "ça" | "cela" | "ce" | "tout" | "chacun" | "personne" | "rien" | "nul") => {
            let n2 = next(2);
            let locution = matches!(
                (n1, n2),
                ("cause", "de" | "d'" | "du" | "des")
                    | ("partir", "de" | "d'" | "du" | "des")
                    | ("côté", "de" | "d'" | "du" | "des")
                    | ("propos", "de" | "d'" | "du" | "des")
                    | ("peu", "près")
                    | ("travers", _)
                    | ("condition", "de" | "d'" | "que" | "qu'")
                    | ("moins", "de" | "d'" | "que" | "qu'")
                    | ("la", "fois")
            ) || (!n1.is_empty() && matches!(n1, "nouveau" | "présent" | "bientôt" | "demain" | "pied" | "vélo"))
                || matches!(prev, "grâce" | "quant" | "face" | "jusqu'");
            if locution && (matches!(prev, "grâce" | "quant" | "face" | "jusqu'") || !cx.toks.get(i).is_some_and(|t| t.sentence_start) || n1 != "peu")
            {
                return cx.fix_word(i, "Confusion : ici, il faut la préposition « à ».".into(), "à".into());
            }
            None
        }
        // `il ses trompé`, `il ces trompé`, `il c'est trompé` → `il s'est trompé`
        "ses" | "ces" if subject3(prev) => cx.fix_word(i, "Confusion : ici, il faut « s'est » (verbe pronominal).".into(), "s'est".into()),
        "c'" if subject3(prev) && n1 == "est" => cx.issue(i, i + 1, "Confusion : ici, il faut « s'est » (verbe pronominal).".into(), "s'est"),
        _ => None,
    }
}

/// ça/sa, ce/se, on/ont, son/sont, peu/peut, quand/quant, s'en/sans, n'y/ni, où/ou, et/est.
fn homophones_of_words(cx: &Ctx, i: usize) -> Option<Issue> {
    let w = cx.w(i);
    let next = |k: usize| if cx.joined(i + k) { cx.w(i + k) } else { "" };
    let prev = if i > 0 && cx.joined(i) { cx.w(i - 1) } else { "" };
    let n1 = next(1);
    let subject3 = |s: &str| matches!(s, "il" | "elle" | "on");
    match w {
        // `sa va` → `ça va`
        "sa" if matches!(
            n1,
            "va" | "fait"
                | "ne"
                | "n'"
                | "me"
                | "m'"
                | "te"
                | "t'"
                | "suffit"
                | "dépend"
                | "marche"
                | "y"
                | "veut"
                | "peut"
                | "doit"
                | "sera"
                | "serait"
                | "devient"
                | "arrive"
                | "commence"
                | "continue"
                | "vaut"
                | "suffira"
                | "irait"
                | "ira"
                | "allait"
        ) || (prev == "comme" && cx.toks.get(i + 1).is_none_or(|t| !t.joined)) =>
        {
            cx.fix_word(i, "Confusion : ici, il faut « ça » (cela).".into(), "ça".into())
        }
        // `il ce lave` → `il se lave`
        "ce" if matches!(prev, "il" | "elle" | "on" | "ils" | "elles" | "ne" | "n'") && !matches!(n1, "que" | "qu'" | "qui" | "dont") => {
            cx.fix_word(i, "Confusion : ici, il faut le pronom « se ».".into(), "se".into())
        }
        // `ils on` → `ils ont`, `ils son` → `ils sont`
        "on" if matches!(prev, "ils" | "elles") => cx.fix_word(i, "Confusion : ici, il faut « ont » (verbe avoir).".into(), "ont".into()),
        "son" if matches!(prev, "ils" | "elles") => cx.fix_word(i, "Confusion : ici, il faut « sont » (verbe être).".into(), "sont".into()),
        // `Ont va` → `On va`
        "ont"
            if cx.toks.get(i).is_some_and(|t| t.sentence_start)
                && matches!(
                    n1,
                    "va" | "peut"
                        | "doit"
                        | "a"
                        | "est"
                        | "fait"
                        | "dit"
                        | "sait"
                        | "veut"
                        | "ne"
                        | "n'"
                        | "se"
                        | "s'"
                        | "y"
                        | "en"
                        | "vient"
                        | "verra"
                ) =>
        {
            cx.fix_word(i, "Confusion : ici, il faut le pronom « on ».".into(), "on".into())
        }
        // `il peu` → `il peut`, `je peu` → `je peux`
        "peu" if subject3(prev) || matches!(prev, "ça" | "cela") => {
            cx.fix_word(i, "Confusion : ici, il faut « peut » (verbe pouvoir).".into(), "peut".into())
        }
        "peu" if matches!(prev, "je" | "tu") => cx.fix_word(i, "Confusion : ici, il faut « peux » (verbe pouvoir).".into(), "peux".into()),
        // `quand à` → `quant à`
        "quand" if matches!(n1, "à" | "aux") => cx.fix_word(i, "Confusion : on écrit « quant à ».".into(), "quant".into()),
        // `il sans va` → `il s'en va`
        "sans" if matches!(prev, "il" | "elle" | "on" | "ils" | "elles") => {
            cx.fix_word(i, "Confusion : ici, il faut « s'en » (se + en).".into(), "s'en".into())
        }
        // `il ni a` → `il n'y a`
        "ni" if n1 == "a" && prev == "il" => cx.issue(i, i + 1, "Confusion : on écrit « n'y a ».".into(), "n'y a"),
        // `d'ou` → `d'où`, `partout ou` → `partout où`
        "ou" if matches!(prev, "d'" | "jusqu'" | "partout" | "là")
            && (prev != "là" || matches!(n1, "il" | "elle" | "on" | "ils" | "elles" | "je" | "tu" | "nous" | "vous")) =>
        {
            cx.fix_word(i, "Confusion : ici, il faut « où » (le lieu).".into(), "où".into())
        }
        // `il et` → `il est`
        "et" if matches!(prev, "il" | "on") && !matches!(n1, "elle" | "elles" | "moi" | "toi" | "lui") => {
            cx.fix_word(i, "Confusion : ici, il faut « est » (verbe être).".into(), "est".into())
        }
        _ => None,
    }
}

/// Le nom qui suit un déterminant n'en a pas le nombre.
fn agreement(cx: &Ctx, i: usize) -> Option<Issue> {
    let det = cx.w(i);
    let plural = PLURAL_DET.contains(&det);
    if !plural && !SINGULAR_DET.contains(&det) {
        return None;
    }
    let prev = if i > 0 && cx.joined(i) { cx.w(i - 1) } else { "" };
    // `tu les manges`, `il la regarde` : un pronom, pas un déterminant.
    if matches!(det, "le" | "la" | "l'" | "les") && BEFORE_PRONOUN.contains(&prev) {
        return None;
    }
    // `il ses trompé`, `ils son partis` : des homophones de `s'est`, `sont`.
    if matches!(det, "ses" | "ces" | "son" | "sa") && matches!(prev, "il" | "elle" | "on" | "ils" | "elles") {
        return None;
    }
    let n = i + 1;
    if !cx.joined(n) || !cx.plain(n) || cx.toks.get(n).is_some_and(|t| t.cap) {
        return None;
    }
    let x = cx.w(n);
    if NO_PLURAL.contains(&x) {
        return None;
    }
    if matches!(det, "le" | "la" | "l'" | "les")
        && BEFORE_PRONOUN_INFINITIVE.contains(&prev)
        && ["er", "ir", "re", "oir"].iter().any(|e| x.ends_with(e))
    {
        return None;
    }
    if plural {
        if x.ends_with(['s', 'x', 'z']) {
            return None;
        }
        // Un nom ou un adjectif : une entrée du dictionnaire, ou le féminin d'une entrée.
        let base = cx.is_stem(x) || (x.ends_with('e') && cx.is_stem(&x[..x.len() - 1]));
        if !base || !cx.ok(x) {
            return None;
        }
        // `pour les manger` ; `les porte` (il les porte) : une forme verbale possible.
        if let Some(stem) = x.strip_suffix("er")
            && cx.verb1(stem)
        {
            return None;
        }
        if det == "les"
            && let Some(stem) = x.strip_suffix('e')
            && cx.verb1(stem)
        {
            return None;
        }
        let good = [format!("{x}s"), format!("{x}x"), x.strip_suffix("al").map(|s| format!("{s}aux")).unwrap_or_default()]
            .into_iter()
            .find(|g| !g.is_empty() && cx.ok(g))?;
        return cx.fix_word(n, format!("Accord : après « {det} », le mot se met au pluriel : « {good} »."), good);
    }
    // Singulier : `la maisons` → `la maison`, `chaque jours` → `chaque jour`.
    if !x.ends_with(['s', 'x']) || cx.is_stem(x) || !cx.ok(x) {
        return None;
    }
    let mut candidates = vec![x[..x.len() - 1].to_string()];
    if let Some(s) = x.strip_suffix("aux") {
        candidates.push(format!("{s}al"));
        candidates.push(format!("{s}ail"));
    }
    let good = candidates.into_iter().find(|c| c.chars().count() >= 2 && cx.is_stem(c) && cx.ok(c))?;
    // `la porte` / `il la portes` : une forme de verbe aussi ? On laisse.
    if let Some(stem) = good.strip_suffix('e')
        && cx.verb1(stem)
        && matches!(det, "le" | "la" | "l'")
    {
        return None;
    }
    cx.fix_word(n, format!("Accord : après « {det} », le mot reste au singulier : « {good} »."), good)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn issues(text: &str) -> Vec<Issue> {
        let d = super::super::dictionary();
        let mut out = Vec::new();
        check(text, &d, &mut out);
        out
    }

    /// Les corrections proposées pour `text`, avec le mot fautif : `["test→teste"]`.
    fn fixes(text: &str) -> Vec<String> {
        issues(text).iter().map(|i| format!("{}→{}", &text[i.start..i.end], i.suggestions.first().map_or("", String::as_str))).collect()
    }

    #[test]
    fn the_sentence_from_the_association() {
        let t = "Je test un text vierge et je tente une faux d’orthographes et là rien ne se passse.";
        assert_eq!(fixes(t), ["test→teste"]);
    }

    #[test]
    fn conjugation_after_a_subject_pronoun() {
        for (text, fix) in [
            ("je test la machine", "test→teste"),
            ("Je mangent une pomme.", "mangent→mange"),
            ("tu mange trop", "mange→manges"),
            ("Tu test souvent.", "test→testes"),
            ("il manges vite", "manges→mange"),
            ("on travail ensemble", "travail→travaille"),
            ("ils mange ensemble", "mange→mangent"),
            ("elles parles fort", "parles→parlent"),
            ("Vous mangé trop.", "mangé→mangez"),
            ("je ne te parles plus", "parles→parle"),
        ] {
            assert_eq!(fixes(text), [fix], "{text}");
        }
    }

    #[test]
    fn participle_and_infinitive() {
        for (text, fix) in [
            ("j'ai manger une pomme", "manger→mangé"),
            ("Nous avons déjà parler de cela.", "parler→parlé"),
            ("Il est aller au marché.", "aller→allé"),
            ("je vais mangé", "mangé→manger"),
            ("Il faut parlé plus fort.", "parlé→parler"),
            ("pour mangez", "mangez→manger"),
            ("tu peux le regardé", "regardé→regarder"),
        ] {
            assert_eq!(fixes(text), [fix], "{text}");
        }
    }

    #[test]
    fn homophones() {
        for (text, fix) in [
            ("il à faim", "à→a"),
            ("Il y à du monde.", "à→a"),
            ("Je viens a cause de toi.", "a→à"),
            ("grâce a toi", "a→à"),
            ("Sa va bien ?", "Sa→Ça"),
            ("il ce lave", "ce→se"),
            ("il ses trompé", "ses→s'est"),
            ("Elle c'est trompée.", "c'est→s'est"),
            ("ils on raison", "on→ont"),
            ("elles son parties", "son→sont"),
            ("Ont va au cinéma.", "Ont→On"),
            ("il peu venir", "peu→peut"),
            ("je peu venir", "peu→peux"),
            ("quand à moi", "quand→quant"),
            ("il sans va", "sans→s'en"),
            ("d'ou viens-tu ?", "ou→où"),
        ] {
            assert_eq!(fixes(text), [fix], "{text}");
        }
    }

    #[test]
    fn agreement_after_a_determiner() {
        for (text, fix) in [
            ("les chat dorment", "chat→chats"),
            ("des maison anciennes", "maison→maisons"),
            ("plusieurs livre", "livre→livres"),
            ("mes ami sont là", "ami→amis"),
            ("la maisons est grande", "maisons→maison"),
            ("chaque jours", "jours→jour"),
            ("un chevaux", "chevaux→cheval"),
            ("les journal", "journal→journaux"),
        ] {
            assert_eq!(fixes(text), [fix], "{text}");
        }
    }

    /// Des phrases justes, choisies pour piéger les règles : aucune remarque.
    #[test]
    fn correct_french_is_left_alone() {
        for text in [
            "Je teste un texte vierge et je tente une faute d’orthographe.",
            "Tu les manges, il la regarde, nous les aimons.",
            "Il est fier de son fils ; elle est boulangère, il est boulanger.",
            "Il s'est tu. Elle s'est tue. Il a tu la vérité.",
            "Pour les manger, il faut les cuire.",
            "Le temps passe, le pays change, le bras me fait mal, le corps aussi.",
            "Mon fils et ses amis sont partis à la mer.",
            "C'est sa maison, et ça va très bien.",
            "Il a peur, il a faim, il a raison, il a cause gagnée.",
            "Je suis, tu es, il est, nous sommes, vous êtes, ils sont.",
            "Je finis, je prends, je sers, je bois, je dis, je fais, je vais.",
            "Il finit, il prend, il vend, il sort, il dort, il met, il dit, il fait.",
            "Ils mangent, elles parlent, ils finissent, elles prennent.",
            "Vous mangez, vous parlez, je vous parle, il vous aime, pour vous parler.",
            "J'ai mangé, tu as parlé, nous avons fini, ils ont pris.",
            "Il est allé au marché, elle est arrivée hier.",
            "Je vais manger, tu peux venir, il doit partir, il faut parler.",
            "À cause de lui, à partir de demain, à côté de la gare.",
            "Il a la clé, il a un chat, elle a deux enfants.",
            "Les enfants jouent, des maisons anciennes, plusieurs livres, mes amis.",
            "Les plus grands, des fois, les uns et les autres, les mêmes.",
            "Chaque jour, la maison, un cheval, les journaux, au moins, du temps.",
            "Ce que je dis, ce qui compte, ce sont des amis.",
            "Où vas-tu ? D'où viens-tu ? Là où il est.",
            "Peu à peu, il peut venir ; peu de gens le savent.",
            "Quant à moi, quand il viendra, quand au bout du compte.",
            "Il s'en va, sans lui, sans arrêt.",
            "Il n'y a rien, ni lui ni moi.",
            "On a fini. On est arrivés. Ils ont fini.",
            "Le son est fort. Ils sont là. Son chat dort.",
            "Ça marche, sa sœur, ça va, sa voiture va bien.",
            "Elle et moi, lui et elle, toi et moi.",
            "Il se lave, ce livre, ne se rend pas.",
            "Ces livres, ses amis, c'est lui, il s'est levé.",
            "Mon dernier livre, le premier jour, il est léger.",
            "Les cent pas, les mille feux, les vingt ans.",
            "J'aime les lettres et les arts ; les gens heureux.",
            "Vous avez mangé ? Vous êtes fatigué.",
            "Je les ai vus, tu les as pris, il les a mangés.",
            "Dis-je, ai-je raison, suis-je là ?",
        ] {
            assert!(fixes(text).is_empty(), "{text}: {:?}", fixes(text));
        }
    }
}
