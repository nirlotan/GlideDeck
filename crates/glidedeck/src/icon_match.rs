//! Picks an icon for each bullet from its words, offline: a hand-made table
//! first, then icons whose own name is one of the words.

use glide_core::outline::Bullet;
use glide_render::ICONS;

/// Icon, then the words (or beginnings of words, with a trailing `*`) that suggest it.
const WORDS: &[(&str, &str)] = &[
    ("target", "goal* objective* target* aim focus* purpose decision* okr*"),
    ("users-three", "people team* group* audience communit* staff crew member* everyone together*"),
    ("user", "user* customer* client* person* persona profile"),
    ("handshake", "partner* deal* agree* trust* collaborat* alliance negotiat*"),
    ("timer", "clock minute* timer deadline* duration cap quick*"),
    ("clock", "time* hour* schedul* wait* late"),
    ("calendar-check", "calendar* week* month* monday tuesday wednesday thursday friday date* event* day* quarter* year* plan*"),
    ("file-text", "brief* document* report* page* paper* contract* article* summary read*"),
    ("note-pencil", "write* writing note* draft* edit* journal"),
    ("list-checks", "list* task* todo checklist* step* priorit*"),
    ("flag-banner", "own* milestone* finish* flag* action* responsib* leader*"),
    ("rocket-launch", "launch* ship* release* rocket* startup* deploy* boost*"),
    ("lightning", "speed* fast* energy power* instant* electric* rapid*"),
    ("trend-up", "grow* growth increas* scale* scaling improv* rise* rising progress* trend*"),
    ("trend-down", "decreas* reduc* declin* drop* fewer less lower*"),
    ("chart-bar", "data* metric* measur* analy* statistic* kpi* number* result* performance dashboard*"),
    ("currency-dollar", "money price* pricing cost* revenue* budget* sale* fund* invest* profit* pay* financ* cash"),
    ("piggy-bank", "save* saving* bank*"),
    ("shopping-cart", "shop* buy* purchase* order* retail* ecommerce store*"),
    ("shield-check", "safe* secur* protect* privacy complian* risk* insur*"),
    ("lock", "lock* password* encrypt* access"),
    ("magnifying-glass", "search* find* research* discover* explor* investigat* audit* review*"),
    ("lightbulb", "idea* insight* innovat* think* creativ* inspir* learn* tip*"),
    ("graduation-cap", "teach* train* educat* school* student* course* skill* universit*"),
    ("book-open", "book* story stories guide* knowledge librar* histor* lesson*"),
    ("chat-circle-dots", "talk* chat* discuss* conversation* messag* feedback speak* communicat* question* ask*"),
    ("megaphone", "market* announc* promot* campaign* advertis* voice* brand*"),
    ("envelope", "mail* email* invit* newsletter* inbox send* letter*"),
    ("phone", "phone* call* contact*"),
    ("heart", "thank* gratitude grateful appreciat* love* health* care* caring wellbeing wellness passion* loyal*"),
    ("smiley", "happy happi* smile* fun joy* satisf* delight*"),
    ("star", "quality best excellen* star* rating* favorite* favourite* premium"),
    ("trophy", "win* success* award* achiev* champion* compet* victor*"),
    ("gear", "process* system* setting* configur* operat* engine* mechan* automat* workflow*"),
    ("wrench", "fix* repair* maint* tool* support*"),
    ("hammer", "build* construct* make* making create* creating"),
    ("code", "code* coding software develop* program* engineer* api* tech*"),
    ("robot", "ai robot* bot* agent* machine* model*"),
    ("cloud", "cloud* hosting server* online saas"),
    ("database", "database* storage warehouse* record*"),
    ("devices", "device* mobile app* laptop* computer* screen* digital"),
    ("palette", "design* color* colour* art* style* visual* paint*"),
    ("pencil-ruler", "prototype* sketch* wireframe*"),
    ("test-tube", "test* experiment* lab* science* pilot* trial*"),
    ("globe-hemisphere-west", "world* global* international* web* internet countr* language* market"),
    ("map-pin", "place* location* local* address* visit* city cities destination*"),
    ("compass", "direction* strateg* vision* navigat* mission* guid* north"),
    ("path", "journey* path* road* route* roadmap*"),
    ("airplane-tilt", "travel* flight* fly* trip* vacation*"),
    ("truck", "deliver* logistic* supply* transport* freight*"),
    ("package", "product* package* packag* box* inventory"),
    ("factory", "factory factories manufactur* production industr*"),
    ("buildings", "company companies business* office* enterprise* corporate organization* organisation*"),
    ("house", "home* house* housing famil* rent*"),
    ("leaf", "green* nature* sustain* environment* eco* organic* climate*"),
    ("tree", "tree* forest* root* branch*"),
    ("sun", "sun* morning* summer* solar bright* weather*"),
    ("moon", "night* sleep* rest* evening* close"),
    ("drop", "water* ocean* rain* clean* liquid*"),
    ("fork-knife", "food* eat* meal* lunch* dinner* restaurant* cook* recipe*"),
    ("coffee", "coffee break* breakfast tea cafe*"),
    ("barbell", "exercise* fitness gym* strong* strength* workout*"),
    ("sneaker-move", "walk* run running move* movement sport* active*"),
    ("stethoscope", "doctor* medic* hospital* patient* clinic*"),
    ("ear", "listen* hear* sound* audio"),
    ("eye", "see* look* watch* visib* transparen* view* observ*"),
    ("camera", "photo* camera* picture* image*"),
    ("video-camera", "video* film* movie* record stream*"),
    ("music-notes", "music* song* sing* concert*"),
    ("game-controller", "game* gaming play*"),
    ("gift", "gift* reward* bonus* present* offer* free"),
    ("scales", "legal* law* balance* fair* justice compar* ethic* equal*"),
    ("puzzle-piece", "integrat* solution* solv* puzzle* piece* connect* fit*"),
    ("share-network", "share* sharing network* link* distribut* social"),
    ("arrows-clockwise", "repeat* cycle* renew* recycl* refresh* updat* iterat* again change* habit*"),
    ("check-circle", "check* done complet* approv* verif* confirm* decide* yes ready"),
    ("warning", "warn* problem* issue* danger* alert* mistake* error* challeng* threat*"),
    ("prohibit", "stop* avoid* never block* ban* without"),
    ("key", "key* unlock* essential* important*"),
    ("play-circle", "start* begin* kickoff"),
    ("hand-heart", "help* volunteer* donat* charit* support give* giving"),
    ("crown", "lead* king* queen* luxury"),
    ("binoculars", "future* forecast* outlook predict* next"),
    ("funnel", "filter* funnel* select* narrow*"),
    ("stack", "layer* stack* platform* foundation* level*"),
];

/// Icons that suit any point, for words that suggest nothing.
const NEUTRAL: [&str; 9] = ["star-four", "sparkle", "diamond", "seal-check", "asterisk", "cube", "flower", "push-pin", "bookmark-simple"];

/// Words that open a title without saying what it is about.
const FILLER: [&str; 18] = ["the", "with", "and", "for", "from", "your", "our", "that", "this", "more", "most", "into", "each", "every", "one", "has", "are", "not"];

fn exists(name: &str) -> bool {
    ICONS.iter().any(|(n, _)| *n == name)
}

fn matches(word: &str, pattern: &str) -> bool {
    match pattern.strip_suffix('*') {
        // Short stems such as "own*" also match only near-whole words ("owner", not "ownership-like" noise).
        Some(stem) if stem.len() <= 3 => word.strip_prefix(stem).is_some_and(|rest| rest.len() <= 3),
        Some(stem) => word.starts_with(stem),
        None => word == pattern,
    }
}

/// The icons `text` suggests, best first. English puts what a phrase is about
/// at its end ("Cap the clock"), so later words count more.
fn suggestions(text: &str) -> Vec<&'static str> {
    let lower = text.to_lowercase();
    let words: Vec<&str> = lower.split(|c: char| !c.is_alphanumeric()).filter(|w| w.len() >= 2 && !FILLER.contains(w)).collect();
    let mut out = Vec::new();
    for word in words.iter().rev() {
        out.extend(WORDS.iter().filter(|(_, list)| list.split(' ').any(|p| matches(word, p))).map(|(icon, _)| *icon));
    }
    for word in words.iter().rev().filter(|w| w.len() >= 4) {
        let single = word.strip_suffix('s').unwrap_or(word);
        out.extend(ICONS.iter().map(|(n, _)| *n).filter(|n| n == word || *n == single));
    }
    out
}

/// An icon for every bullet: the one it asks for, or one its words suggest.
/// Suggested icons are not repeated on a slide.
pub fn pick(bullets: &[Bullet]) -> Vec<String> {
    let mut used: Vec<String> = bullets.iter().filter_map(|b| b.icon.clone()).filter(|i| exists(i)).collect();
    bullets
        .iter()
        .map(|b| {
            if let Some(icon) = b.icon.as_ref().filter(|i| exists(i)) {
                return icon.clone();
            }
            let icon = suggestions(&b.title)
                .into_iter()
                .chain(suggestions(&b.text))
                .chain(NEUTRAL)
                .find(|i| !used.iter().any(|u| u == i))
                .unwrap_or(NEUTRAL[0])
                .to_owned();
            used.push(icon.clone());
            icon
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_icon_in_the_tables_exists() {
        for name in WORDS.iter().map(|(n, _)| *n).chain(NEUTRAL) {
            assert!(exists(name), "{name} is not in the icon library");
        }
    }

    #[test]
    fn words_choose_fitting_icons_without_repeats() {
        let pick_for = |titles: &[&str]| pick(&titles.iter().map(|t| Bullet::new(*t, "")).collect::<Vec<_>>());
        assert_eq!(
            pick_for(&["Start with a goal", "Invite fewer people", "Share a brief", "Cap the clock", "End with owners"]),
            ["target", "users-three", "file-text", "timer", "flag-banner"]
        );
        let same = pick_for(&["Growth", "Growth", "Growth", "xyzzy", "שלום", "", "?", "Growth"]);
        let mut unique = same.clone();
        unique.sort();
        unique.dedup();
        assert_eq!(unique.len(), same.len(), "{same:?}");
        assert_eq!(pick_for(&["Acorns"]), ["acorn"], "an icon's own name works");
    }

    #[test]
    fn a_chosen_icon_wins_and_an_unknown_one_is_replaced() {
        let b = |icon: &str| Bullet { icon: Some(icon.into()), ..Bullet::new("Goal", "") };
        assert_eq!(pick(&[Bullet::new("Goal", ""), b("target")])[1], "target");
        assert_ne!(pick(&[Bullet::new("Goal", ""), b("target")])[0], "target");
        assert_eq!(pick(&[b("no-such-icon")]), ["target"]);
    }
}
