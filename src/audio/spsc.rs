use std::cell::{Cell, UnsafeCell};
use std::marker::PhantomData;
use std::mem::MaybeUninit;
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};

const CAP: usize = 1024;

struct Inner<T> {
    head: AtomicUsize,
    tail: AtomicUsize,
    slots: [UnsafeCell<MaybeUninit<T>>; CAP],
}

// SAFETY: `head` is only written by the producer half and `tail` only by the
// consumer half. A slot is owned by exactly one side at a time, handed over
// with Acquire/Release pairing. Both halves are `!Sync` (see below), so there
// is at most one producer and one consumer.
unsafe impl<T: Send> Send for Inner<T> {}
unsafe impl<T: Send> Sync for Inner<T> {}

impl<T> Drop for Inner<T> {
    fn drop(&mut self) {
        let head = *self.head.get_mut();
        let mut tail = *self.tail.get_mut();
        while tail != head {
            unsafe {
                (*self.slots[tail % CAP].get()).assume_init_drop();
            }
            tail = tail.wrapping_add(1);
        }
    }
}

pub struct Sender<T> {
    inner: Arc<Inner<T>>,
    _single_producer: PhantomData<Cell<()>>,
}

pub struct Receiver<T> {
    inner: Arc<Inner<T>>,
    _single_consumer: PhantomData<Cell<()>>,
}

// The `Cell<()>` marker keeps both halves `Send` (when `T: Send`) but `!Sync`,
// so they cannot be shared between threads, only moved.
unsafe impl<T: Send> Send for Sender<T> {}
unsafe impl<T: Send> Send for Receiver<T> {}

pub fn channel<T>() -> (Sender<T>, Receiver<T>) {
    let inner = Arc::new(Inner { head: AtomicUsize::new(0), tail: AtomicUsize::new(0), slots: [(); CAP].map(|()| UnsafeCell::new(MaybeUninit::uninit())) });
    (Sender { inner: inner.clone(), _single_producer: PhantomData }, Receiver { inner, _single_consumer: PhantomData })
}

impl<T> Sender<T> {
    pub fn push(&self, value: T) -> Result<(), T> {
        let head = self.inner.head.load(Ordering::Relaxed);
        let tail = self.inner.tail.load(Ordering::Acquire);
        if head.wrapping_sub(tail) >= CAP {
            return Err(value);
        }
        unsafe {
            (*self.inner.slots[head % CAP].get()).write(value);
        }
        self.inner.head.store(head.wrapping_add(1), Ordering::Release);
        Ok(())
    }
}

impl<T> Receiver<T> {
    pub fn pop(&self) -> Option<T> {
        let tail = self.inner.tail.load(Ordering::Relaxed);
        let head = self.inner.head.load(Ordering::Acquire);
        if tail == head {
            return None;
        }
        let value = unsafe { (*self.inner.slots[tail % CAP].get()).assume_init_read() };
        self.inner.tail.store(tail.wrapping_add(1), Ordering::Release);
        Some(value)
    }

    pub fn drain(&self) -> Vec<T> {
        let mut out = Vec::new();
        while let Some(value) = self.pop() {
            out.push(value);
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fifo_order_empty_and_full() {
        let (tx, rx) = channel();
        assert_eq!(rx.pop(), None);
        for i in 0..100 {
            tx.push(i).unwrap();
        }
        for i in 0..100 {
            assert_eq!(rx.pop(), Some(i));
        }
        assert_eq!(rx.pop(), None);
        for i in 0..CAP as u32 {
            tx.push(i).unwrap();
        }
        assert!(tx.push(999).is_err());
    }

    #[test]
    fn moves_values_between_threads() {
        let (tx, rx) = channel();
        let producer = std::thread::spawn(move || {
            for i in 0..10_000 {
                while tx.push(format!("v{i}")).is_err() {
                    std::thread::yield_now();
                }
            }
        });
        let mut count = 0;
        while count < 10_000 {
            while rx.pop().is_some() {
                count += 1;
            }
            std::thread::yield_now();
        }
        producer.join().unwrap();
        assert_eq!(count, 10_000);
    }
}
