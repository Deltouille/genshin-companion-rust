//! What the figures and banners tabs list, as pure functions: the 5★ history
//! filtered by how the 50/50 went and ordered, its lowest and highest pity and
//! its streaks (drawn by `stats.rs`); the banners of one version or all,
//! ordered (drawn by `banners.rs`).

use wish_core::data::Banner;
use wish_core::engine::{BannerPulls, PoolAnalysis, Pull, RateUpOutcome};
use wish_core::model::Rarity;

/// Which 5★ the history lists, by how their 50/50 went.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum FiveFilter {
    #[default]
    All,
    Won,
    /// Lost, or (never in the game) not the rate-up while guaranteed.
    Lost,
    Guaranteed,
}

impl FiveFilter {
    pub(super) const ALL: [FiveFilter; 4] = [Self::All, Self::Won, Self::Lost, Self::Guaranteed];

    pub(super) fn label(self) -> String {
        match self {
            Self::All => t!("history-five-all"),
            Self::Won => t!("history-five-won"),
            Self::Lost => t!("history-five-lost"),
            Self::Guaranteed => t!("history-five-guaranteed"),
        }
    }

    fn keeps(self, outcome: Option<RateUpOutcome>) -> bool {
        match self {
            Self::All => true,
            Self::Won => outcome == Some(RateUpOutcome::Won),
            Self::Lost => matches!(
                outcome,
                Some(RateUpOutcome::Lost | RateUpOutcome::LostWhileGuaranteed)
            ),
            Self::Guaranteed => outcome == Some(RateUpOutcome::Guaranteed),
        }
    }
}

/// The order of the 5★ history.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum FiveSort {
    #[default]
    Newest,
    Oldest,
    LowestPity,
    HighestPity,
    Name,
}

impl FiveSort {
    pub(super) const ALL: [FiveSort; 5] = [
        Self::Newest,
        Self::Oldest,
        Self::LowestPity,
        Self::HighestPity,
        Self::Name,
    ];

    pub(super) fn label(self) -> String {
        match self {
            Self::Newest => t!("history-sort-newest"),
            Self::Oldest => t!("history-sort-oldest"),
            Self::LowestPity => t!("history-sort-lowest-pity"),
            Self::HighestPity => t!("history-sort-highest-pity"),
            Self::Name => t!("history-sort-name"),
        }
    }
}

/// The pool's 5★ the filter keeps, in the order asked (the newest first
/// among equals).
pub(super) fn fives(pool: &PoolAnalysis, filter: FiveFilter, sort: FiveSort) -> Vec<&Pull> {
    let mut fives: Vec<&Pull> = pool
        .pulls
        .iter()
        .rev()
        .filter(|pull| pull.wish.rarity == Rarity::Five)
        .filter(|pull| filter.keeps(pull.rate_up.map(|rate_up| rate_up.outcome())))
        .collect();
    let pity = |pull: &&Pull| pull.pity.unwrap_or(0);
    // Stable sorts: equals keep the newest first.
    match sort {
        FiveSort::Newest => {}
        FiveSort::Oldest => fives.reverse(),
        FiveSort::LowestPity => fives.sort_by_key(pity),
        FiveSort::HighestPity => fives.sort_by_key(|pull| std::cmp::Reverse(pity(pull))),
        FiveSort::Name => fives.sort_by(|a, b| {
            wish_core::i18n::item_name(&a.wish.name).cmp(wish_core::i18n::item_name(&b.wish.name))
        }),
    }
    fives
}

/// The 5★ history at a glance.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct FiveSummary {
    /// The lowest pity a 5★ came at, and the highest.
    pub(super) lowest: u32,
    pub(super) highest: u32,
    /// 50/50s won in a row up to now, and the most ever; on a banner with a
    /// 50/50 only (a guaranteed 5★ neither counts nor breaks a run).
    pub(super) streaks: Option<(u32, u32)>,
}

/// `None` before the first 5★.
pub(super) fn five_summary(pool: &PoolAnalysis) -> Option<FiveSummary> {
    let pities = || {
        pool.pulls
            .iter()
            .filter(|pull| pull.wish.rarity == Rarity::Five)
            .map(|pull| pull.pity.unwrap_or(0))
    };
    Some(FiveSummary {
        lowest: pities().min()?,
        highest: pities().max()?,
        streaks: pool
            .stats
            .rate_five
            .map(|rate| (rate.current_win_streak, rate.longest_win_streak)),
    })
}

/// The order of the banner cards.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum BannerSort {
    #[default]
    Newest,
    MostWishes,
    /// The banner whose luckiest 5★ came soonest first; those without a 5★
    /// last.
    LowestPity,
}

impl BannerSort {
    pub(super) const ALL: [BannerSort; 3] = [Self::Newest, Self::MostWishes, Self::LowestPity];

    pub(super) fn label(self) -> String {
        match self {
            Self::Newest => t!("history-banner-sort-newest"),
            Self::MostWishes => t!("history-banner-sort-wishes"),
            Self::LowestPity => t!("history-banner-sort-pity"),
        }
    }
}

/// A version's major number: 7 for "7.3".
fn major(version: &str) -> Option<u32> {
    version.split('.').next()?.trim().parse().ok()
}

/// The major versions of the banners wished on, newest first.
pub(super) fn majors(pool: &PoolAnalysis, banners: &[Banner]) -> Vec<u32> {
    let mut majors: Vec<u32> = pool
        .banners
        .iter()
        .filter_map(|range| major(banners.get(range.banner)?.version.as_deref()?))
        .collect();
    majors.sort_unstable_by(|a, b| b.cmp(a));
    majors.dedup();
    majors
}

/// The banners wished on, of version `major` (all of them for `None`), in
/// the order asked (the newest first among equals).
pub(super) fn banners_shown<'a>(
    pool: &'a PoolAnalysis,
    banners: &[Banner],
    only: Option<u32>,
    sort: BannerSort,
) -> Vec<&'a BannerPulls> {
    let mut shown: Vec<&BannerPulls> = pool
        .banners
        .iter()
        .rev()
        .filter(|range| match only {
            None => true,
            Some(only) => {
                banners
                    .get(range.banner)
                    .and_then(|banner| major(banner.version.as_deref()?))
                    == Some(only)
            }
        })
        .collect();
    let lowest_five = |range: &&BannerPulls| {
        pool.pulls[range.pulls.clone()]
            .iter()
            .filter(|pull| pull.wish.rarity == Rarity::Five)
            .map(|pull| pull.pity.unwrap_or(0))
            .min()
            .unwrap_or(u32::MAX)
    };
    match sort {
        BannerSort::Newest => {}
        BannerSort::MostWishes => {
            shown.sort_by_key(|range| std::cmp::Reverse(range.pulls.len()));
        }
        BannerSort::LowestPity => shown.sort_by_key(lowest_five),
    }
    shown
}

#[cfg(test)]
mod tests {
    use wish_core::data::GameData;
    use wish_core::engine::{self, Analysis};
    use wish_core::import::paimon;
    use wish_core::model::Pool;

    use super::*;

    const SAMPLE: &str = include_str!("../../../../../wish-core/tests/fixtures/paimon-sample.json");

    fn analysis() -> Analysis {
        let data = GameData::embedded();
        let batch = paimon::parse(SAMPLE.as_bytes(), data).unwrap();
        let account = &batch.accounts[0];
        engine::analyze(
            account.wishes.clone(),
            account.server,
            &account.manual_counters,
            data,
        )
    }

    #[test]
    fn the_filters_keep_the_outcome_asked_and_the_orders_hold() {
        let analysis = analysis();
        let pool = analysis.pool(Pool::CharacterEvent).unwrap();
        let all = fives(pool, FiveFilter::All, FiveSort::Newest);
        assert!(!all.is_empty());
        // Newest first, and the filters split them without loss.
        assert!(all.windows(2).all(|w| w[0].wish.time >= w[1].wish.time));
        let split: usize = [FiveFilter::Won, FiveFilter::Lost, FiveFilter::Guaranteed]
            .into_iter()
            .map(|filter| fives(pool, filter, FiveSort::Newest).len())
            .sum();
        assert_eq!(split, all.len());
        let lost = fives(pool, FiveFilter::Lost, FiveSort::Newest);
        assert!(lost.iter().all(|pull| !pull.rate_up.unwrap().featured));

        let by_pity = fives(pool, FiveFilter::All, FiveSort::LowestPity);
        assert!(by_pity.windows(2).all(|w| w[0].pity <= w[1].pity));
        let oldest = fives(pool, FiveFilter::All, FiveSort::Oldest);
        assert_eq!(
            oldest.first().map(|p| &p.wish.id),
            all.last().map(|p| &p.wish.id)
        );
    }

    #[test]
    fn the_summary_reads_the_pities_and_the_streaks() {
        let analysis = analysis();
        let pool = analysis.pool(Pool::CharacterEvent).unwrap();
        let summary = five_summary(pool).unwrap();
        let pities: Vec<u32> = fives(pool, FiveFilter::All, FiveSort::Newest)
            .iter()
            .map(|pull| pull.pity.unwrap())
            .collect();
        assert_eq!(summary.lowest, *pities.iter().min().unwrap());
        assert_eq!(summary.highest, *pities.iter().max().unwrap());
        let (now, best) = summary.streaks.unwrap();
        assert!(now <= best);
    }

    #[test]
    fn banners_go_by_version_and_order() {
        let analysis = analysis();
        let data = GameData::embedded();
        let pool = analysis.pool(Pool::CharacterEvent).unwrap();
        let banners = data.banners.for_pool(Pool::CharacterEvent);
        let majors = majors(pool, banners);
        assert!(!majors.is_empty());
        assert!(majors.windows(2).all(|w| w[0] > w[1]));

        let all = banners_shown(pool, banners, None, BannerSort::Newest);
        assert_eq!(all.len(), pool.banners.len());
        assert!(all.windows(2).all(|w| w[0].pulls.start > w[1].pulls.start));
        let of_one: usize = majors
            .iter()
            .map(|major| banners_shown(pool, banners, Some(*major), BannerSort::Newest).len())
            .sum();
        assert_eq!(of_one, all.len());

        let most = banners_shown(pool, banners, None, BannerSort::MostWishes);
        assert!(
            most.windows(2)
                .all(|w| w[0].pulls.len() >= w[1].pulls.len())
        );
        assert_eq!(major("7.3"), Some(7));
        assert_eq!(major("Luna I"), None);
    }
}
