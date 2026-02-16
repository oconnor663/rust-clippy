#![warn(clippy::ref_as_future)]
#![allow(clippy::needless_borrows_for_generic_args, clippy::let_underscore_future)]

extern crate tokio;

use std::future::{Future, IntoFuture};
use std::pin::pin;

async fn foo() {}

fn takes_future<F: Future>(_f: F) {}
fn takes_two_futures<F1: Future, F2: Future>(_f1: F1, _f2: F2) {}
fn takes_pin<F: Future>(_f: std::pin::Pin<&mut F>) {}
fn takes_into_future<F: IntoFuture>(_f: F) {}

fn main() {
    let p = pin!(foo());
    takes_future(p);
    //~^ ref_as_future

    let p1 = pin!(foo());
    let p2 = pin!(foo());
    takes_two_futures(p1, p2);
    //~^ ref_as_future
    //~| ref_as_future

    let p = pin!(foo());
    takes_pin(p);

    takes_future(foo());

    takes_future(&mut std::future::ready(()));
    //~^ ref_as_future

    takes_two_futures(&mut std::future::ready(1), &mut std::future::ready(2));
    //~^ ref_as_future
    //~| ref_as_future

    let p = pin!(foo());
    takes_into_future(p);
    //~^ ref_as_future

    takes_into_future(&mut std::future::ready(()));
    //~^ ref_as_future

    takes_into_future(foo());

    let _ = async {
        let p1 = pin!(foo());
        tokio::select! {
            //~^ ref_as_future
            _ = p1 => {},
        }

        let mut p2 = pin!(foo());
        tokio::select! {
            //~^ ref_as_future
            _ = &mut p2 => {},
        }

        tokio::select! {
            _ = foo() => {},
        }
    };
}
