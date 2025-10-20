use std::{
    pin::Pin,
    task::{Context, Poll},
};

use futures_util::{Stream, TryStream, ready};
use pin_project::pin_project;

#[pin_project]
pub struct OrChain<L, R> {
    #[pin]
    left: Option<L>,
    #[pin]
    right: Option<R>,
}

impl<L: TryStream<Ok = T, Error = E>, R: TryStream<Ok = T, Error = E>, T, E> Stream
    for OrChain<L, R>
{
    type Item = Result<T, E>;

    fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        let mut this = self.project();
        if let Some(left) = this.left.as_mut().as_pin_mut() {
            if let Some(item) = ready!(left.try_poll_next(cx)?) {
                this.right.set(None);
                return Poll::Ready(Some(Ok(item)));
            } else {
                this.left.set(None);
            }
        }
        if let Some(right) = this.right.as_pin_mut() {
            right.try_poll_next(cx)
        } else {
            Poll::Ready(None)
        }
    }
}

pub trait OrChainExt: Sized + Stream {
    fn or_chain<R>(self, right: R) -> OrChain<Self, R> {
        OrChain {
            left: Some(self),
            right: Some(right),
        }
    }
}

impl<T: Stream> OrChainExt for T {}
