//! A browser visualizer for Morph. [`scene`] computes every drawn number
//! through the crate's own API, [`camera`] the orbit that projects it,
//! [`pace`] how a slider walks under the Rate and [`link`] the address that
//! carries the controls; on `wasm32` the `web` module draws it with WebGL2
//! and redraws rotation, pan and zoom without recomputing.

// Page paths omit only `morph::`. Resolve imports (including types and
// variants) and associated items separately; neither is called to print it.
// Literal pieces let a static label include paths without allocating.
macro_rules! path {
    (@check $s:literal) => {};
    (@check [$($p:ident)::+]) => {
        #[allow(unused_imports)]
        use morph::$($p)::+ as _;
    };
    (@check [$($p:ident)::+ => $item:ident]) => { let _ = morph::$($p)::+::$item; };
    (@text $s:literal) => { $s };
    (@text [$first:ident $(:: $p:ident)* $(=> $item:ident)?]) => {
        concat!(stringify!($first) $(, "::", stringify!($p))* $(, "::", stringify!($item))?)
    };
    ($($p:ident)::+ $(=> $item:ident)?) => { path!([$($p)::+ $(=> $item)?]) };
    ($($part:tt),+) => {{
        $(path!(@check $part);)+
        concat!($(path!(@text $part)),+)
    }};
}

pub mod camera;
#[cfg(any(target_arch = "wasm32", test))]
mod knife;
pub mod link;
pub mod pace;
pub mod scene;
#[cfg(any(target_arch = "wasm32", test))]
mod search_cut;
pub mod slider;

#[cfg(target_arch = "wasm32")]
mod web;
