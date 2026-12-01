// Private in-process sidecar: message identity, never PTS alone, owns the scope.
use std::{collections::VecDeque, sync::{Arc, Weak}};

pub struct ReferenceMessages<M, T> {
    entries: VecDeque<(Weak<M>, Vec<(i64, T)>)>,
    limit: usize,
}

impl<M, T: Copy> ReferenceMessages<M, T> {
    pub fn new(limit: usize) -> Self {
        assert!(limit > 0);
        Self { entries: VecDeque::new(), limit }
    }

    pub fn publish(&mut self, message: &Arc<M>, values: Vec<(i64, T)>) -> bool {
        let owner = Arc::downgrade(message);
        self.entries.retain(|(entry, _)| entry.strong_count() > 0 && !entry.ptr_eq(&owner));
        if values.is_empty() || values.len() > 16 || values.iter().enumerate().any(|(i, (pts, _))|
            *pts < 0 || values[..i].iter().any(|(previous, _)| previous == pts)) {
            return false;
        }
        while self.entries.len() >= self.limit { self.entries.pop_front(); }
        self.entries.push_back((owner, values));
        true
    }

    pub fn lookup(&self, message: &Arc<M>, pts: i64) -> Option<T> {
        if pts < 0 { return None; }
        self.entries.iter().rev().find(|(owner, _)| owner.upgrade()
            .is_some_and(|owner| Arc::ptr_eq(&owner, message)))?
            .1.iter().find(|(output_pts, _)| *output_pts == pts).map(|(_, value)| *value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn equal_pts_and_contents_do_not_cross_message_identity() {
        let first=Arc::new(vec![1u8]);let second=Arc::new(vec![1u8]);
        let mut registry=ReferenceMessages::new(4);
        assert!(registry.publish(&first,vec![(10,7)]));
        assert_eq!(registry.lookup(&second,10),None);
        assert_eq!(registry.lookup(&first.clone(),10),Some(7));
        assert_eq!(registry.lookup(&first,10),Some(7),"one viewer must not consume another's metadata");
        assert_eq!(registry.lookup(&first,11),None);
    }

    #[test]
    fn metadata_does_not_keep_encoded_message_payload_alive() {
        let message=Arc::new(vec![0u8;1024]);let weak=Arc::downgrade(&message);
        let mut registry=ReferenceMessages::new(4);
        registry.publish(&message,vec![(0,1)]);
        assert_eq!(Arc::strong_count(&message),1);
        drop(message);assert!(weak.upgrade().is_none());
        let next=Arc::new(vec![1u8]);registry.publish(&next,vec![(0,2)]);
        assert_eq!(registry.entries.len(),1);
        assert_eq!(registry.lookup(&next,0),Some(2));
    }

    #[test]
    fn capacity_eviction_is_an_unknown_result_for_the_old_message() {
        let messages=[Arc::new(1),Arc::new(2),Arc::new(3)];
        let mut registry=ReferenceMessages::new(2);
        for (index,message) in messages.iter().enumerate() {registry.publish(message,vec![(0,index)]);}
        assert_eq!(registry.entries.len(),2);
        assert_eq!(registry.lookup(&messages[0],0),None);
        assert_eq!(registry.lookup(&messages[2],0),Some(2));
    }

    #[test]
    fn invalid_republication_cannot_leave_stale_values() {
        let message=Arc::new(1);let mut registry=ReferenceMessages::new(2);
        for invalid in [vec![],vec![(-1,1)],vec![(0,1),(0,2)],(0..17).map(|pts|(pts,1)).collect()] {
            assert!(registry.publish(&message,vec![(0,9)]));
            assert!(!registry.publish(&message,invalid));
            assert_eq!(registry.lookup(&message,0),None);
        }
    }
}
