use std::{cell::UnsafeCell, ops::Deref, ptr::NonNull, sync::atomic::{AtomicUsize, fence}};
use std::sync::atomic::Ordering::*;

struct ArcData<T> {
    /// Number of `Arc`s
    data_ref_count: AtomicUsize,
    /// Number of `Arc`s and `Weak`s combined.
    alloc_ref_count: AtomicUsize,
    /// The data. `None` if there's only weak pointers left.
    data: UnsafeCell<Option<T>>
}

pub struct Arc<T> {
    weak: Weak<T>
}

pub struct Weak<T> {
    ptr: NonNull<ArcData<T>>
} 

unsafe impl<T:Send + Sync> Send for Weak<T> {}
unsafe impl<T:Send + Sync> Sync for Weak<T> {}

impl<T> Arc<T> {
    pub fn new(data: T) -> Arc<T> {
        Arc {
            weak: Weak {
                ptr: NonNull::from(Box::leak(Box::new(ArcData{
                    alloc_ref_count: AtomicUsize::new(1),
                    data_ref_count: AtomicUsize::new(1),
                    data: UnsafeCell::new(Some(data))
                })))
            }
        }
    }
    pub fn get_mut(arc: &mut Self) -> Option<&mut T> {
        if arc.weak.data().alloc_ref_count.load(Relaxed) == 1{
            fence(std::sync::atomic::Ordering::Acquire);

            let arcdata = unsafe { arc.weak.ptr.as_mut()};
            let option = arcdata.data.get_mut();
            let data = option.as_mut().unwrap();
            Some(data)
        } else {
            None
        }
    }
    pub fn downgrade(arc: &Self) -> Weak<T> {
        arc.weak.clone()
    }
}


impl<T> Weak<T> {
    fn data(&self) -> &ArcData<T>{
        unsafe {self.ptr.as_ref()}
    }
    pub fn upgrade(&self) -> Option<Arc<T>> {
        let mut n = self.data().data_ref_count.load(Relaxed);
        loop {
            if n == 0 {
                return None;
            }
            assert!(n < usize::MAX);
            if let Err(e) = self.data()
                                        .data_ref_count
                                        .compare_exchange_weak(n, n+1, Relaxed, Relaxed) {
                n = e;
                continue;
            }
            return Some(Arc {weak: self.clone()});
        }
    }
}
impl<T> Deref for Arc<T> {
    type Target = T;
    fn deref(&self) -> &T {
        let ptr = self.weak.data().data.get();
        unsafe {(*ptr).as_ref().unwrap()}
    }
}
impl<T> Clone for Weak<T> {
    fn clone(&self) -> Self {
        if self.data().alloc_ref_count.fetch_add(1, std::sync::atomic::Ordering::Relaxed) > usize::MAX/2 {
            std::process::abort();
        }
        Weak {ptr : self.ptr}
    }
}

impl<T> Clone for Arc<T> {
    fn clone(&self) -> Self {
        let weak = self.weak.clone();
        if weak.data().data_ref_count.fetch_add(1, std::sync::atomic::Ordering::Relaxed) > usize::MAX/2 {
            std::process::abort();
        }
        Arc {weak}
    }
}
impl<T> Drop for Weak<T> {
    fn drop(&mut self) {
        if self.data().alloc_ref_count.fetch_sub(1, std::sync::atomic::Ordering::Release) == 1 {
            fence(std::sync::atomic::Ordering::Acquire);
            unsafe {
                drop(Box::from_raw(self.ptr.as_ptr()))
            }
        }
    }
}
impl<T> Drop for Arc<T> {
    fn drop(&mut self) {
        if self.weak.data().data_ref_count.fetch_sub(1, std::sync::atomic::Ordering::Release) == 1 {
            fence(std::sync::atomic::Ordering::Acquire);
            let ptr = self.weak.data().data.get();
            unsafe {
                (*ptr) = None;
            }
        }
    }
}