use std::alloc::{GlobalAlloc, Layout, System};
use std::hint::black_box;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

use laravel::testing::prelude::*;
use laravel_i18n::{I18nServiceProvider, Translator};

struct Counting;

static ALLOCATIONS: AtomicUsize = AtomicUsize::new(0);

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOCATIONS.fetch_add(1, Ordering::Relaxed);
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static GLOBAL: Counting = Counting;

const ITERATIONS: u32 = 1_000_000;

fn measure(name: &str, mut lookup: impl FnMut()) {
    for _ in 0..10_000 {
        lookup();
    }

    let allocations = ALLOCATIONS.load(Ordering::Relaxed);
    let started = Instant::now();
    for _ in 0..ITERATIONS {
        lookup();
    }
    let elapsed = started.elapsed();
    let allocated = ALLOCATIONS.load(Ordering::Relaxed) - allocations;

    println!(
        "{name:<40} {:>8.1} ns/lookup {:>6.2} allocations/lookup",
        elapsed.as_nanos() as f64 / f64::from(ITERATIONS),
        allocated as f64 / f64::from(ITERATIONS),
    );
}

#[tokio::main]
async fn main() {
    let app = Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([("APP_LOCALE", "cs"), ("APP_FALLBACK_LOCALE", "en")])
        .with_providers(|providers| {
            providers.add(I18nServiceProvider::new(laravel_i18n::embed!("tests/lang")));
        })
        .create();
    let translator = app.resolve::<Translator>().await;

    measure("Translator::get_in, plain text", || {
        black_box(translator.get_in("cs", black_box("messages.welcome"), &[]));
    });
    measure("Translator::get_in, fallback locale", || {
        black_box(translator.get_in("cs", black_box("messages.only_english"), &[]));
    });
    app.scope(async || {
        measure("trans, plain text", || {
            black_box(laravel_i18n::trans(black_box("messages.welcome")));
        });
        measure("trans_with, one placeholder", || {
            black_box(laravel_i18n::trans_with(
                black_box("messages.greeting"),
                &[("name", &"Ada")],
            ));
        });
        measure("trans_with, plural", || {
            black_box(laravel_i18n::trans_with(black_box("messages.apples"), &[("count", &5)]));
        });
    })
    .await;
}
