//! Host-private metadata, scoped to the exact serialized frame owner.
use std::sync::{Arc,Mutex,OnceLock};

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(crate) struct VideoReference {
    pub disposable:bool,
    pub required_predecessor_pts:Option<i64>,
}

#[path = "../../scripts/video_reference_messages.rs"]
mod messages;

#[derive(Default)]
pub(crate) struct FrameReferences {
    registry:OnceLock<Mutex<messages::ReferenceMessages<Vec<u8>,VideoReference>>>,
}

impl FrameReferences {
    pub fn record(&self,frame:&Arc<Vec<u8>>,pts:i64,key:bool,reference:Option<VideoReference>)->bool {
        let valid=reference.filter(|info|pts>=0&&!frame.is_empty()&&if key {
            !info.disposable&&info.required_predecessor_pts.is_none()
        }else{info.required_predecessor_pts.is_some_and(|parent|parent>=0&&parent<pts)});
        let values=valid.map(|info|vec![(pts,info)]).unwrap_or_default();
        let registry=if values.is_empty(){self.registry.get()}else{
            Some(self.registry.get_or_init(||Mutex::new(messages::ReferenceMessages::new(256))))
        };
        registry.and_then(|registry|registry.lock().ok()).is_some_and(|mut registry|registry.publish(frame,values))
    }

    pub fn get(&self,frame:&Arc<Vec<u8>>,pts:i64)->Option<VideoReference> {
        self.registry.get()?.lock().ok()?.lookup(frame,pts)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_owner_and_business_scope_are_required_even_for_equal_pts_and_bytes() {
        let first=FrameReferences::default();let second=FrameReferences::default();
        let frame=Arc::new(vec![1,2,3]);let reference=Some(VideoReference {disposable:true,required_predecessor_pts:Some(10)});
        assert!(first.record(&frame,20,false,reference));
        assert_eq!(first.get(&frame.clone(),20),reference);
        assert!(second.get(&frame,20).is_none());
        assert!(first.get(&Arc::new((*frame).clone()),20).is_none());
        assert!(first.get(&frame,21).is_none());
        assert_eq!(Arc::strong_count(&frame),1);
    }
    #[test]
    fn unknown_is_lazy_and_invalid_metadata_never_leaves_old_values() {
        let registry=FrameReferences::default();let frame=Arc::new(vec![1]);
        assert!(!registry.record(&frame,10,true,None));assert!(registry.registry.get().is_none());
        assert!(registry.record(&frame,10,true,Some(VideoReference {disposable:false,required_predecessor_pts:None})));
        assert!(!registry.record(&frame,10,true,Some(VideoReference {disposable:true,required_predecessor_pts:None})));
        assert!(registry.get(&frame,10).is_none());
        assert!(!registry.record(&frame,20,false,Some(VideoReference {disposable:false,required_predecessor_pts:None})));
        assert!(registry.get(&frame,20).is_none());
    }
}
