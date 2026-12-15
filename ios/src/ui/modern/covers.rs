//! Download and downsample at most two images concurrently. Only the small
//! thumbnails reach the main queue. The cache may evict them under pressure.
use super::*;
use std::collections::{HashSet, VecDeque};

#[repr(C)]
struct Size(f64, f64);
// SAFETY: CGSize is a pair of CGFloat on arm64.
unsafe impl Encode for Size {
    const ENCODING: Encoding = Encoding::Struct("CGSize", &[Encoding::Double, Encoding::Double]);
}

struct Queue {
    cache: Id,
    running: HashSet<Url>,
    waiting: VecDeque<Url>,
}

thread_local! {
    static IMAGES: RefCell<Queue> = RefCell::new(unsafe{
        let cache:Id=msg_send![class!(NSCache),new];
        let _:()=msg_send![cache,setCountLimit:48usize];
        Queue{cache,running:HashSet::new(),waiting:VecDeque::new()}
    });
}

fn cover(row: &Row) -> Option<&Url> {
    if let Action::Details(_, url) = &row.2 {
        url.as_ref()
    } else {
        None
    }
}

pub(super) fn configure(config: Id, i: usize) {
    let Some(url) = APP.with_borrow(|a| cover(a.pages.last()?.1.get(i)?).cloned()) else {
        return;
    };
    let cache = IMAGES.with_borrow(|q| q.cache);
    unsafe {
        let image: Id = msg_send![cache,objectForKey:ns(url.as_str())];
        let props: Id = msg_send![config, imageProperties];
        let _: () = msg_send![props,setMaximumSize:Size(84.,56.)];
        let _: () = msg_send![props,setReservedLayoutSize:Size(84.,56.)];
        let _: () = msg_send![props,setCornerRadius:8f64];
        if !image.is_null() {
            let _: () = msg_send![config,setImage:image];
            return;
        }
        let placeholder: Id = msg_send![class!(UIImage),systemImageNamed:ns("film")];
        let _: () = msg_send![config,setImage:placeholder];
    }
    IMAGES.with_borrow_mut(|q| {
        if !q.running.contains(&url) && !q.waiting.contains(&url) {
            if q.waiting.len() >= 24 {
                q.waiting.pop_front();
            }
            q.waiting.push_back(url);
        }
    });
    pump();
}

fn pump() {
    let next = IMAGES.with_borrow_mut(|q| {
        if q.running.len() >= 2 {
            return None;
        }
        let url = q.waiting.pop_front()?;
        q.running.insert(url.clone());
        Some(url)
    });
    let Some(url) = next else { return };
    std::thread::spawn(move || {
        let image:Id=CLIENT.artwork(&url).ok().map_or(null_mut(),|bytes|{
            autoreleasepool(|_| unsafe{
                let data:Id=msg_send![class!(NSData),dataWithBytes:bytes.as_ptr().cast::<c_void>(),length:bytes.len()];
                let source:Id=msg_send![class!(UIImage),imageWithData:data];
                if source.is_null() {return null_mut();}
                let scaled:Id=msg_send![source,imageByPreparingThumbnailOfSize:Size(252.,168.)];
                if scaled.is_null(){return null_mut();}
                msg_send![scaled,retain]
            })
        });
        // The callback owns the box and balances the thumbnail retain.
        let result = Box::into_raw(Box::new((url, image)));
        unsafe {
            dispatch_async_f(&raw const _dispatch_main_q, result.cast(), finished);
        }
    });
}

extern "C" fn finished(raw: *mut c_void) {
    let (url, image) = unsafe { *Box::from_raw(raw.cast::<(Url, Id)>()) };
    let cache = IMAGES.with_borrow_mut(|q| {
        q.running.remove(&url);
        q.cache
    });
    if !image.is_null() {
        let (vc, indices) = APP.with_borrow(|a| {
            let indices = a
                .pages
                .last()
                .into_iter()
                .flat_map(|p| p.1.iter().enumerate())
                .filter(|(_, r)| cover(r) == Some(&url))
                .map(|(i, _)| i)
                .collect::<Vec<_>>();
            (a.controller, indices)
        });
        unsafe {
            let _: () = msg_send![cache,setObject:image,forKey:ns(url.as_str())];
            if !indices.is_empty() && !vc.is_null() {
                let table: Id = msg_send![vc, tableView];
                for i in indices {
                    let path: Id =
                        msg_send![class!(NSIndexPath),indexPathForRow:i as isize,inSection:0isize];
                    let cell: Id = msg_send![table,cellForRowAtIndexPath:path];
                    if !cell.is_null() {
                        let config: Id = msg_send![cell, contentConfiguration];
                        let _: () = msg_send![config,setImage:image];
                        let _: () = msg_send![cell,setContentConfiguration:config];
                    }
                }
            }
            let _: () = msg_send![image, release];
        }
    }
    pump();
}

pub(super) fn clear_pending() {
    IMAGES.with_borrow_mut(|q| q.waiting.clear());
}
