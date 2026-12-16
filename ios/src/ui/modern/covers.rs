//! Two concurrent decodes, bounded queue and a cost-limited thumbnail cache.
//! A weak map binds visible UIImageViews to their current URL and resolution.
//! A late response can never set artwork on a recycled card for another show.
use super::*;
use std::collections::{HashSet, VecDeque};

#[derive(Clone, Hash, PartialEq, Eq)]
struct Request {
    url: Url,
    large: bool,
}
impl Request {
    fn key(&self) -> Id {
        ns(&format!("{}:{}", self.large, self.url))
    }
    fn width(&self) -> f64 {
        if self.large { 1024. } else { 480. }
    }
}

struct Queue {
    cache: Id,
    views: Id,
    running: HashSet<Request>,
    waiting: VecDeque<Request>,
}

thread_local! {
    static IMAGES: RefCell<Queue> = RefCell::new(unsafe{
        let cache:Id=msg_send![class!(NSCache),new];
        let _:()=msg_send![cache,setCountLimit:48usize];
        let _:()=msg_send![cache,setTotalCostLimit:20usize * 1024 * 1024];
        let bindings:Id=msg_send![class!(NSMapTable),weakToStrongObjectsMapTable];
        let views:Id=msg_send![bindings, retain];
        Queue{cache,views,running:HashSet::new(),waiting:VecDeque::new()}
    });
}

pub(super) fn bind(view: Id, url: Option<&Url>, large: bool) {
    let (cache, views) = IMAGES.with_borrow(|q| (q.cache, q.views));
    unsafe {
        let _: () = msg_send![views,removeObjectForKey:view];
        let _: () = msg_send![view,setImage:null_mut::<AnyObject>()];
    }
    let Some(url) = url else { return };
    let request = Request {
        url: url.clone(),
        large,
    };
    let key = request.key();
    unsafe {
        let image: Id = msg_send![cache,objectForKey:key];
        if !image.is_null() {
            let _: () = msg_send![view,setImage:image];
            return;
        }
        let _: () = msg_send![views,setObject:key,forKey:view];
    }
    IMAGES.with_borrow_mut(|q| {
        if q.running.contains(&request) || q.waiting.contains(&request) {
            return;
        }
        if q.waiting.len() >= 48 {
            q.waiting.pop_front();
        }
        if large {
            q.waiting.push_front(request)
        } else {
            q.waiting.push_back(request)
        }
    });
    pump();
}

fn pump() {
    let next = IMAGES.with_borrow_mut(|q| {
        if q.running.len() >= 2 {
            return None;
        }
        let request = q.waiting.pop_front()?;
        q.running.insert(request.clone());
        Some(request)
    });
    let Some(request) = next else { return };
    std::thread::spawn(move || {
        let image:Id=CLIENT.artwork(&request.url).ok().map_or(null_mut(),|bytes|{
            autoreleasepool(|_| unsafe{
                let data:Id=msg_send![class!(NSData),dataWithBytes:bytes.as_ptr().cast::<c_void>(),length:bytes.len()];
                let source:Id=msg_send![class!(UIImage),imageWithData:data];
                if source.is_null() {return null_mut();}
                let width=request.width();
                let scaled:Id=msg_send![source,imageByPreparingThumbnailOfSize:Size(width,width*0.625)];
                if scaled.is_null(){return null_mut();}
                msg_send![scaled,retain]
            })
        });
        let result = Box::into_raw(Box::new((request, image)));
        unsafe {
            dispatch_async_f(&raw const _dispatch_main_q, result.cast(), finished);
        }
    });
}

extern "C" fn finished(raw: *mut c_void) {
    let (request, image) = unsafe { *Box::from_raw(raw.cast::<(Request, Id)>()) };
    let (cache, views) = IMAGES.with_borrow_mut(|q| {
        q.running.remove(&request);
        (q.cache, q.views)
    });
    let key = request.key();
    unsafe {
        if !image.is_null() {
            let cost = (request.width().powi(2) * 2.5) as usize;
            let _: () = msg_send![cache,setObject:image,forKey:key,cost:cost];
        }
        let iter: Id = msg_send![views, keyEnumerator];
        let targets: Id = msg_send![iter, allObjects];
        let count: usize = msg_send![targets, count];
        for i in 0..count {
            let view: Id = msg_send![targets,objectAtIndex:i];
            let bound: Id = msg_send![views,objectForKey:view];
            if bound.is_null() {
                continue;
            }
            let matches: Bool = msg_send![bound,isEqualToString:key];
            if matches.as_bool() {
                if !image.is_null() {
                    let _: () = msg_send![view,setImage:image];
                }
                let _: () = msg_send![views,removeObjectForKey:view];
            }
        }
        if !image.is_null() {
            let _: () = msg_send![image, release];
        }
    }
    pump();
}

pub(super) fn clear_pending() {
    IMAGES.with_borrow_mut(|q| q.waiting.clear());
}
