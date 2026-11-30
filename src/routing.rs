use std::future::Future;

use laravel::routing::{Route, Router};

use crate::{Feed, Feedable};

/// Register GET and HEAD on the framework router. The async loader runs per request and
/// returns entries or application models implementing [`Feedable`]. Query filtering,
/// ordering, limits, and HTML preparation belong to the application.
/// Loader errors propagate unchanged; rendering errors become HTTP 500 errors.
/// Use the native router's `prefix(...).group(...)` to group feeds.
pub fn register_feed<'a, F, Fut, T>(
    router: &'a mut Router,
    path: &str,
    feed: Feed,
    loader: F,
) -> &'a mut Route
where
    F: Fn() -> Fut + Clone + Send + Sync + 'static,
    Fut: Future<Output = laravel::Result<Vec<T>>> + Send + 'static,
    T: Feedable + 'static,
{
    router.get(path, move || {
        let feed = feed.clone();
        let items = loader();
        async move {
            feed.feedables(items.await?)
                .to_response()
                .map_err(|error| laravel::Error::new(500, error))
        }
    })
}
