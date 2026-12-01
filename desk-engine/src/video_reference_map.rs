//! Per-viewer source PTS translation. Missing evidence stays reliable/unknown.
use scrap::codec::EncodedReferenceMetadata;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MappedReference {
    pub disposable: bool,
    pub required_predecessor_pts: Option<i64>,
}

#[derive(Default)]
pub struct ReferenceMap {
    last_output: Option<i64>,
    last_source: Option<i64>,
    required: Option<(i64, i64)>,
}

impl ReferenceMap {
    pub fn reset(&mut self) {
        self.last_source = None;
        self.required = None;
    }

    pub fn can_replay_key(&self, output_pts: i64) -> bool {
        self.required.is_some_and(|(_, required)| required == output_pts)
    }

    pub fn map(&mut self, source_pts: i64, output_pts: i64, key: bool,
        info: Option<EncodedReferenceMetadata>) -> Option<MappedReference>
    {
        if source_pts < 0 || output_pts < 0 || self.last_output.is_some_and(|previous| output_pts <= previous) {
            self.reset();return None;
        }
        self.last_output = Some(output_pts);
        let Some(info) = info else { self.reset();return None; };
        if info.key != key || (key && (info.disposable || info.required_predecessor_pts.is_some())) {
            self.reset();return None;
        }
        if key {
            self.last_source = Some(source_pts);
            self.required = Some((source_pts, output_pts));
            return Some(MappedReference { disposable: false, required_predecessor_pts: None });
        }
        let Some((required_source, required_output)) = self.required else { self.reset();return None; };
        if self.last_source.is_none_or(|previous| source_pts <= previous) ||
            info.required_predecessor_pts != Some(required_source) {
            self.reset();return None;
        }
        self.last_source = Some(source_pts);
        if !info.disposable { self.required = Some((source_pts, output_pts)); }
        Some(MappedReference { disposable: info.disposable, required_predecessor_pts: Some(required_output) })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn info(key: bool, disposable: bool, parent: Option<i64>) -> Option<EncodedReferenceMetadata> {
        Some(EncodedReferenceMetadata { key, disposable, required_predecessor_pts: parent })
    }

    #[test]
    fn two_viewers_translate_the_same_source_to_their_own_output_pts() {
        let mut first=ReferenceMap::default();let mut second=ReferenceMap::default();
        first.map(0,100,true,info(true,false,None)).unwrap();
        second.map(0,900,true,info(true,false,None)).unwrap();
        assert_eq!(first.map(10,101,false,info(false,true,Some(0))).unwrap().required_predecessor_pts,Some(100));
        assert_eq!(second.map(10,901,false,info(false,true,Some(0))).unwrap().required_predecessor_pts,Some(900));
        assert_eq!(first.map(20,102,false,info(false,false,Some(0))).unwrap().required_predecessor_pts,Some(100));
        assert_eq!(first.map(30,103,false,info(false,true,Some(20))).unwrap().required_predecessor_pts,Some(102));
    }

    #[test]
    fn refresh_and_restarted_source_require_a_new_key_without_output_rollback() {
        let mut map=ReferenceMap::default();
        map.map(50,100,true,info(true,false,None)).unwrap();map.reset();
        assert!(map.map(60,101,false,info(false,false,Some(50))).is_none());
        assert!(map.map(0,102,true,info(true,false,None)).is_some());
        assert!(map.map(1,100,false,info(false,true,Some(0))).is_none());
        assert!(map.map(2,103,false,info(false,false,Some(0))).is_none());
        assert!(map.map(0,104,true,info(true,false,None)).is_some());
    }

    #[test]
    fn unknown_or_wrong_parent_invalidates_the_chain_until_a_key() {
        let mut map=ReferenceMap::default();map.map(0,100,true,info(true,false,None));
        assert!(map.map(10,101,false,None).is_none());
        assert!(map.map(20,102,false,info(false,true,Some(0))).is_none());
        map.map(30,103,true,info(true,false,None)).unwrap();
        assert!(map.map(40,104,false,info(false,true,Some(0))).is_none());
        assert!(map.map(50,105,false,info(false,false,Some(30))).is_none());
    }

    #[test]
    fn malformed_key_and_duplicate_source_are_not_accepted() {
        let mut map=ReferenceMap::default();
        assert!(map.map(0,100,true,info(true,true,None)).is_none());
        assert!(map.map(0,101,true,info(false,false,None)).is_none());
        assert!(map.map(0,102,true,info(true,false,Some(0))).is_none());
        map.map(0,103,true,info(true,false,None)).unwrap();
        assert!(map.map(0,104,false,info(false,true,Some(0))).is_none());
        assert!(map.map(-1,105,true,info(true,false,None)).is_none());
    }

    #[test]
    fn cached_key_is_replayable_only_before_required_reference_advances() {
        let mut map=ReferenceMap::default();map.map(0,100,true,info(true,false,None));
        assert!(map.can_replay_key(100));
        map.map(10,101,false,info(false,true,Some(0)));assert!(map.can_replay_key(100));
        map.map(20,102,false,info(false,false,Some(0)));assert!(!map.can_replay_key(100));
        map.reset();assert!(!map.can_replay_key(100));
    }
}
