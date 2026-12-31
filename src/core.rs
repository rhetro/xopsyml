// =============================================================================
// Xopsyml Core Engine: The Diagnostic Prism
// "Don't parse. Recognize."
//
// Architecture: Two-Phase Pointer-Relay (Eval & Two-Stage Disjoint Bind)
// - `scope!`: 100% safe Rust (zero unsafe)
// - `focus!`: Single-borrow pointer collection + alias check + batch &mut materialization
//   (Miri Stacked Borrows & Tree Borrows compliant, zero heap allocation)
// =============================================================================

#[macro_export]
macro_rules! scope {
    ($target:expr, $pat:tt => $ok:expr) => {{
        let __target_ref = &$target;
        if $crate::__xopsyml_eval_pat!(__target_ref, $pat) {
            $crate::__xopsyml_bind_pat!(__target_ref, $pat, { $ok })
        }
    }};
    ($target:expr, $pat:tt) => {
        $crate::scope!($target, $pat => {})
    };
}

#[macro_export]
macro_rules! focus {
    ($target:expr, $pat:tt => $ok:expr) => {{
        let __target_mut = &mut $target;
        let __matched = {
            let __target_ref = &*__target_mut; // Eval phase uses immutable ref
            $crate::__xopsyml_eval_pat!(__target_ref, $pat)
        };
        if __matched {
            $crate::__xopsyml_bind_pat_mut!(__target_mut, $pat, { $ok })
        }
    }};
}

// =============================================================================
// Phase 1: Evaluation Layer (Pure Boolean Expression / AST Bloat Prevention)
// =============================================================================

#[macro_export]
#[doc(hidden)]
macro_rules! __xopsyml_eval_pat {
    ($val:expr, ? $var:ident) => { true };
    ($val:expr, _) => { true };
    // Strict empty sequence match (`len == 0`)
    ($val:expr, []) => {
        $val.as_sequence().map_or(false, |__seq| __seq.is_empty())
    };
    ($val:expr, { $($map_tt:tt)* }) => {
        $crate::__xopsyml_eval_map!($val, { $($map_tt)* })
    };
    ($val:expr, [ $($arr_tt:tt)* ]) => {
        $crate::__xopsyml_eval_arr!($val, 0usize, [ $($arr_tt)* ])
    };
    ($val:expr, true) => {
        (*$val == true || $val.as_str() == std::option::Option::Some("true"))
    };
    ($val:expr, false) => {
        (*$val == false || $val.as_str() == std::option::Option::Some("false"))
    };
    ($val:expr, null) => {
        ($val.is_null() || $val.as_str() == std::option::Option::Some("null"))
    };
    ($val:expr, $lit:literal) => {
        (*$val == $lit)
    };
    ($val:expr, $ident:ident) => {
        (*$val == std::stringify!($ident) || $val.as_str() == std::option::Option::Some(std::stringify!($ident)))
    };
}

#[macro_export]
#[doc(hidden)]
macro_rules! __xopsyml_eval_pat_wrapped {
    ($val:expr, ( ? $var:ident )) => {
        true
    };
    ($val:expr, ( $pat:tt )) => {
        $crate::__xopsyml_eval_pat!($val, $pat)
    };
}

#[macro_export]
#[doc(hidden)]
macro_rules! __xopsyml_eval_map {
    ($val:expr, {}) => { $val.is_mapping() };
    ($val:expr, { $k_pat:tt : ? $v_var:ident $(, $($rest:tt)*)? }) => {
        $val.as_mapping().map_or(false, |__map| {
            __map.iter().any(|(__k, __v)| {
                $crate::__xopsyml_eval_pat!(__k, $k_pat) &&
                $crate::__xopsyml_eval_pat!(__v, ? $v_var)
            })
            &&
            $crate::__xopsyml_eval_map!($val, { $($($rest)*)? })
        })
    };
    ($val:expr, { $k_pat:tt : $v_pat:tt $(, $($rest:tt)*)? }) => {
        $val.as_mapping().map_or(false, |__map| {
            __map.iter().any(|(__k, __v)| {
                $crate::__xopsyml_eval_pat!(__k, $k_pat) &&
                $crate::__xopsyml_eval_pat!(__v, $v_pat)
            })
            &&
            $crate::__xopsyml_eval_map!($val, { $($($rest)*)? })
        })
    };
}

#[macro_export]
#[doc(hidden)]
macro_rules! __xopsyml_eval_arr {
    // Recursive terminator for non-empty prefix/skip array patterns
    ($val:expr, $idx:expr, []) => { $val.is_sequence() };
    ($val:expr, $idx:expr, [ .. ]) => { $val.is_sequence() };
    ($val:expr, $idx:expr, [ .. , ? $var:ident $(, $($rest:tt)*)? ]) => {
        $val.as_sequence().map_or(false, |__seq| {
            __seq.iter().enumerate().skip($idx).any(|(__i, __v)| {
                $crate::__xopsyml_eval_pat!(__v, ? $var) &&
                $crate::__xopsyml_eval_arr!($val, __i + 1usize, [ $($($rest)*)? ])
            })
        })
    };
    ($val:expr, $idx:expr, [ .. , $pat:tt $(, $($rest:tt)*)? ]) => {
        $val.as_sequence().map_or(false, |__seq| {
            __seq.iter().enumerate().skip($idx).any(|(__i, __v)| {
                $crate::__xopsyml_eval_pat!(__v, $pat) &&
                $crate::__xopsyml_eval_arr!($val, __i + 1usize, [ $($($rest)*)? ])
            })
        })
    };
    ($val:expr, $idx:expr, [ ? $var:ident $(, $($rest:tt)*)? ]) => {
        $val.as_sequence().map_or(false, |__seq| {
            __seq.get($idx).map_or(false, |__v| {
                $crate::__xopsyml_eval_pat!(__v, ? $var) &&
                $crate::__xopsyml_eval_arr!($val, $idx + 1usize, [ $($($rest)*)? ])
            })
        })
    };
    ($val:expr, $idx:expr, [ $pat:tt $(, $($rest:tt)*)? ]) => {
        $val.as_sequence().map_or(false, |__seq| {
            __seq.get($idx).map_or(false, |__v| {
                $crate::__xopsyml_eval_pat!(__v, $pat) &&
                $crate::__xopsyml_eval_arr!($val, $idx + 1usize, [ $($($rest)*)? ])
            })
        })
    };
}

// =============================================================================
// Phase 2A: Immutable Binding Layer (`scope!` — 100% Safe Rust, Zero Unsafe)
// =============================================================================

#[macro_export]
#[doc(hidden)]
macro_rules! __xopsyml_bind_pat {
    ($val:expr, ? $var:ident, $ok:block) => { { let $var = $val; $ok } };
    ($val:expr, _, $ok:block) => { $ok };
    ($val:expr, [], $ok:block) => { $ok };
    ($val:expr, { $($map_tt:tt)* }, $ok:block) => { $crate::__xopsyml_bind_map!($val, { $($map_tt)* }, $ok) };
    ($val:expr, [ $($arr_tt:tt)* ], $ok:block) => { $crate::__xopsyml_bind_arr!($val, 0usize, [ $($arr_tt)* ], $ok) };
    ($val:expr, true, $ok:block) => { $ok };
    ($val:expr, false, $ok:block) => { $ok };
    ($val:expr, null, $ok:block) => { $ok };
    ($val:expr, $lit:literal, $ok:block) => { $ok };
    ($val:expr, $ident:ident, $ok:block) => { $ok };
}

#[macro_export]
#[doc(hidden)]
macro_rules! __xopsyml_bind_map {
    ($val:expr, {}, $ok:block) => { $ok };
    ($val:expr, { $k_pat:tt : ? $v_var:ident $(, $($rest:tt)*)? }, $ok:block) => {{
        if let std::option::Option::Some((__k_ref, __v_ref)) = $val.as_mapping().and_then(|__map| {
            __map.iter().find(|&(__k, __v)| {
                $crate::__xopsyml_eval_pat!(__k, $k_pat) && $crate::__xopsyml_eval_pat!(__v, ? $v_var)
            })
        }) {
            $crate::__xopsyml_bind_pat!(__k_ref, $k_pat, {
                $crate::__xopsyml_bind_pat!(__v_ref, ? $v_var, {
                    $crate::__xopsyml_bind_map!($val, { $($($rest)*)? }, $ok)
                })
            })
        } else {
            panic!("Xopsyml Internal Error: Trust boundary violated in bind_map.");
        }
    }};
    ($val:expr, { $k_pat:tt : $v_pat:tt $(, $($rest:tt)*)? }, $ok:block) => {{
        if let std::option::Option::Some((__k_ref, __v_ref)) = $val.as_mapping().and_then(|__map| {
            __map.iter().find(|&(__k, __v)| {
                $crate::__xopsyml_eval_pat!(__k, $k_pat) && $crate::__xopsyml_eval_pat!(__v, $v_pat)
            })
        }) {
            $crate::__xopsyml_bind_pat!(__k_ref, $k_pat, {
                $crate::__xopsyml_bind_pat!(__v_ref, $v_pat, {
                    $crate::__xopsyml_bind_map!($val, { $($($rest)*)? }, $ok)
                })
            })
        } else {
            panic!("Xopsyml Internal Error: Trust boundary violated in bind_map.");
        }
    }};
}

#[macro_export]
#[doc(hidden)]
macro_rules! __xopsyml_bind_arr {
    ($val:expr, $idx:expr, [], $ok:block) => { $ok };
    ($val:expr, $idx:expr, [ .. ], $ok:block) => { $ok };
    ($val:expr, $idx:expr, [ .. , ? $var:ident $(, $($rest:tt)*)? ], $ok:block) => {{
        if let std::option::Option::Some((__i, __v_ref)) = $val.as_sequence().and_then(|__seq| {
            __seq.iter().enumerate().skip($idx).find(|&(__i, __v)| {
                $crate::__xopsyml_eval_pat!(__v, ? $var)
                    && $crate::__xopsyml_eval_arr!($val, __i + 1usize, [ $($($rest)*)? ])
            })
        }) {
            $crate::__xopsyml_bind_pat!(__v_ref, ? $var, {
                $crate::__xopsyml_bind_arr!($val, __i + 1usize, [ $($($rest)*)? ], $ok)
            })
        } else {
            panic!("Xopsyml Internal Error: Trust boundary violated in bind_arr (..).");
        }
    }};
    ($val:expr, $idx:expr, [ .. , $pat:tt $(, $($rest:tt)*)? ], $ok:block) => {{
        if let std::option::Option::Some((__i, __v_ref)) = $val.as_sequence().and_then(|__seq| {
            __seq.iter().enumerate().skip($idx).find(|&(__i, __v)| {
                $crate::__xopsyml_eval_pat!(__v, $pat)
                    && $crate::__xopsyml_eval_arr!($val, __i + 1usize, [ $($($rest)*)? ])
            })
        }) {
            $crate::__xopsyml_bind_pat!(__v_ref, $pat, {
                $crate::__xopsyml_bind_arr!($val, __i + 1usize, [ $($($rest)*)? ], $ok)
            })
        } else {
            panic!("Xopsyml Internal Error: Trust boundary violated in bind_arr (..).");
        }
    }};
    ($val:expr, $idx:expr, [ ? $var:ident $(, $($rest:tt)*)? ], $ok:block) => {{
        if let std::option::Option::Some(__v_ref) = $val.as_sequence().and_then(|__seq| {
            __seq.get($idx).filter(|__v| $crate::__xopsyml_eval_pat!(*__v, ? $var))
        }) {
            $crate::__xopsyml_bind_pat!(__v_ref, ? $var, {
                $crate::__xopsyml_bind_arr!($val, $idx + 1usize, [ $($($rest)*)? ], $ok)
            })
        } else {
            panic!("Xopsyml Internal Error: Trust boundary violated in bind_arr.");
        }
    }};
    ($val:expr, $idx:expr, [ $pat:tt $(, $($rest:tt)*)? ], $ok:block) => {{
        if let std::option::Option::Some(__v_ref) = $val.as_sequence().and_then(|__seq| {
            __seq.get($idx).filter(|__v| $crate::__xopsyml_eval_pat!(*__v, $pat))
        }) {
            $crate::__xopsyml_bind_pat!(__v_ref, $pat, {
                $crate::__xopsyml_bind_arr!($val, $idx + 1usize, [ $($($rest)*)? ], $ok)
            })
        } else {
            panic!("Xopsyml Internal Error: Trust boundary violated in bind_arr.");
        }
    }};
}

// =============================================================================
// Phase 2B: Mutable Binding Layer (`focus!` — Two-Stage Disjoint Pointer Relay)
//   Stage 1: Collect all disjoint raw pointers from a single container borrow
//            and strictly reject duplicate/overlapping matches (aliasing guard).
//   Stage 2: Materialize `&mut Value` in batch without re-borrowing the parent.
// =============================================================================

#[macro_export]
#[doc(hidden)]
macro_rules! __xopsyml_bind_pat_mut {
    ($val:expr, ? $var:ident, $ok:block) => { { let $var = $val; $ok } };
    ($val:expr, _, $ok:block) => { $ok };
    ($val:expr, [], $ok:block) => { $ok };
    ($val:expr, { $($map_tt:tt)* }, $ok:block) => { $crate::__xopsyml_bind_map_mut!($val, { $($map_tt)* }, $ok) };
    ($val:expr, [ $($arr_tt:tt)* ], $ok:block) => { $crate::__xopsyml_bind_arr_mut!($val, 0usize, [ $($arr_tt)* ], $ok) };
    ($val:expr, true, $ok:block) => { $ok };
    ($val:expr, false, $ok:block) => { $ok };
    ($val:expr, null, $ok:block) => { $ok };
    ($val:expr, $lit:literal, $ok:block) => { $ok };
    ($val:expr, $ident:ident, $ok:block) => { $ok };
}

// --- Mapping Two-Stage Mutable Binding ---

#[macro_export]
#[doc(hidden)]
macro_rules! __xopsyml_bind_map_mut {
    ($val:expr, {}, $ok:block) => { $ok };
    ($val:expr, { $($map_tt:tt)+ }, $ok:block) => {
        $crate::__xopsyml_bind_map_mut_collect!($val, { $($map_tt)+ }, 0usize, [], $ok)
    };
}

#[macro_export]
#[doc(hidden)]
macro_rules! __xopsyml_bind_map_mut_collect {
    // Terminal: single `iter_mut()` pass collects all disjoint key/value pointers
    (
        $val:expr,
        {},
        $count:expr,
        [ $( ($slot:expr, $k_pat:tt, $v_pat_wrapped:tt), )+ ],
        $ok:block
    ) => {{
        const __FIELD_COUNT: usize = $count;
        let mut __k_ptrs: [*const $crate::serde_yaml::Value; __FIELD_COUNT] =
            [std::ptr::null(); __FIELD_COUNT];
        let mut __v_ptrs: [*mut $crate::serde_yaml::Value; __FIELD_COUNT] =
            [std::ptr::null_mut(); __FIELD_COUNT];

        // Stage 1: Single mutable borrow of parent mapping; disjoint entries via `iter_mut()`
        if let std::option::Option::Some(__map_mut) = $val.as_mapping_mut() {
            for (__k, __v) in __map_mut.iter_mut() {
                let __matched_slot: std::option::Option<usize> = {
                    let __v_ro: &$crate::serde_yaml::Value = &*__v;
                    let mut __slot_opt: std::option::Option<usize> = std::option::Option::None;
                    $(
                        if __v_ptrs[$slot].is_null()
                            && $crate::__xopsyml_eval_pat!(__k, $k_pat)
                            && $crate::__xopsyml_eval_pat_wrapped!(__v_ro, $v_pat_wrapped)
                        {
                            if __slot_opt.is_some() {
                                panic!(
                                    "Xopsyml Aliasing Error: multiple patterns in focus! matched the same mapping entry."
                                );
                            }
                            __slot_opt = std::option::Option::Some($slot);
                        }
                    )+
                    __slot_opt
                };

                if let std::option::Option::Some(__s) = __matched_slot {
                    __k_ptrs[__s] = __k as *const $crate::serde_yaml::Value;
                    __v_ptrs[__s] = __v as *mut $crate::serde_yaml::Value;
                }
            }
        }

        // Verify completeness and strict non-aliasing across all collected pointers
        for __i in 0..__FIELD_COUNT {
            if __k_ptrs[__i].is_null() || __v_ptrs[__i].is_null() {
                panic!("Xopsyml Core Error: Trust boundary violated in bind_map_mut.");
            }
            for __j in (__i + 1)..__FIELD_COUNT {
                if __v_ptrs[__i] == __v_ptrs[__j] {
                    panic!(
                        "Xopsyml Aliasing Error: duplicate mutable reference to the same mapping entry."
                    );
                }
            }
        }

        // Stage 2: Materialize `&mut Value` in batch without touching `$val` again
        $crate::__xopsyml_materialize_map_mut!(
            __k_ptrs,
            __v_ptrs,
            [ $( ($slot, $k_pat, $v_pat_wrapped), )+ ],
            $ok
        )
    }};

    // Accumulate `?var` field
    (
        $val:expr,
        { $k_pat:tt : ? $v_var:ident $(, $($rest:tt)*)? },
        $slot:expr,
        [ $($acc:tt)* ],
        $ok:block
    ) => {
        $crate::__xopsyml_bind_map_mut_collect!(
            $val,
            { $($($rest)*)? },
            $slot + 1usize,
            [ $($acc)* ($slot, $k_pat, (? $v_var)), ],
            $ok
        )
    };

    // Accumulate general pattern field
    (
        $val:expr,
        { $k_pat:tt : $v_pat:tt $(, $($rest:tt)*)? },
        $slot:expr,
        [ $($acc:tt)* ],
        $ok:block
    ) => {
        $crate::__xopsyml_bind_map_mut_collect!(
            $val,
            { $($($rest)*)? },
            $slot + 1usize,
            [ $($acc)* ($slot, $k_pat, ($v_pat)), ],
            $ok
        )
    };
}

#[macro_export]
#[doc(hidden)]
macro_rules! __xopsyml_materialize_map_mut {
    ($k_ptrs:ident, $v_ptrs:ident, [], $ok:block) => { $ok };
    (
        $k_ptrs:ident,
        $v_ptrs:ident,
        [ ($slot:expr, $k_pat:tt, ( ? $v_var:ident )), $($rest:tt)* ],
        $ok:block
    ) => {{
        #[allow(unused_variables)]
        let __k_ref: &$crate::serde_yaml::Value = unsafe { &*$k_ptrs[$slot] };
        let __v_ref: &mut $crate::serde_yaml::Value = unsafe { &mut *$v_ptrs[$slot] };
        $crate::__xopsyml_bind_pat!(__k_ref, $k_pat, {
            $crate::__xopsyml_bind_pat_mut!(__v_ref, ? $v_var, {
                $crate::__xopsyml_materialize_map_mut!($k_ptrs, $v_ptrs, [ $($rest)* ], $ok)
            })
        })
    }};
    (
        $k_ptrs:ident,
        $v_ptrs:ident,
        [ ($slot:expr, $k_pat:tt, ( $v_pat:tt )), $($rest:tt)* ],
        $ok:block
    ) => {{
        #[allow(unused_variables)]
        let __k_ref: &$crate::serde_yaml::Value = unsafe { &*$k_ptrs[$slot] };
        let __v_ref: &mut $crate::serde_yaml::Value = unsafe { &mut *$v_ptrs[$slot] };
        $crate::__xopsyml_bind_pat!(__k_ref, $k_pat, {
            $crate::__xopsyml_bind_pat_mut!(__v_ref, $v_pat, {
                $crate::__xopsyml_materialize_map_mut!($k_ptrs, $v_ptrs, [ $($rest)* ], $ok)
            })
        })
    }};
}

// --- Sequence Two-Stage Mutable Binding ---

#[macro_export]
#[doc(hidden)]
macro_rules! __xopsyml_bind_arr_mut {
    ($val:expr, $idx:expr, [], $ok:block) => { $ok };
    ($val:expr, $idx:expr, [ .. ], $ok:block) => { $ok };
    ($val:expr, $idx:expr, [ $($arr_tt:tt)+ ], $ok:block) => {
        $crate::__xopsyml_bind_arr_mut_collect!($val, $idx, [ $($arr_tt)+ ], 0usize, [], $ok)
    };
}

#[macro_export]
#[doc(hidden)]
macro_rules! __xopsyml_bind_arr_mut_collect {
    // Terminators (0 elements captured)
    ($val:expr, $start_idx:expr, [], 0usize, [], $ok:block) => { $ok };
    ($val:expr, $start_idx:expr, [ .. ], 0usize, [], $ok:block) => { $ok };

    // Terminators (1+ elements to bind)
    ($val:expr, $start_idx:expr, [], $count:expr, [ $($acc:tt)+ ], $ok:block) => {
        $crate::__xopsyml_bind_arr_mut_exec!($val, $start_idx, $count, [ $($acc)+ ], $ok)
    };
    ($val:expr, $start_idx:expr, [ .. ], $count:expr, [ $($acc:tt)+ ], $ok:block) => {
        $crate::__xopsyml_bind_arr_mut_exec!($val, $start_idx, $count, [ $($acc)+ ], $ok)
    };

    // Skip-search element (`.., ?var`)
    (
        $val:expr,
        $start_idx:expr,
        [ .. , ? $var:ident $(, $($rest:tt)*)? ],
        $slot:expr,
        [ $($acc:tt)* ],
        $ok:block
    ) => {
        $crate::__xopsyml_bind_arr_mut_collect!(
            $val,
            $start_idx,
            [ $($($rest)*)? ],
            $slot + 1usize,
            [ $($acc)* ($slot, SKIP, (? $var), [ $($($rest)*)? ]), ],
            $ok
        )
    };

    // Skip-search element (`.., pat`)
    (
        $val:expr,
        $start_idx:expr,
        [ .. , $pat:tt $(, $($rest:tt)*)? ],
        $slot:expr,
        [ $($acc:tt)* ],
        $ok:block
    ) => {
        $crate::__xopsyml_bind_arr_mut_collect!(
            $val,
            $start_idx,
            [ $($($rest)*)? ],
            $slot + 1usize,
            [ $($acc)* ($slot, SKIP, ($pat), [ $($($rest)*)? ]), ],
            $ok
        )
    };

    // Exact-position element (`?var`)
    (
        $val:expr,
        $start_idx:expr,
        [ ? $var:ident $(, $($rest:tt)*)? ],
        $slot:expr,
        [ $($acc:tt)* ],
        $ok:block
    ) => {
        $crate::__xopsyml_bind_arr_mut_collect!(
            $val,
            $start_idx,
            [ $($($rest)*)? ],
            $slot + 1usize,
            [ $($acc)* ($slot, EXACT, (? $var), []), ],
            $ok
        )
    };

    // Exact-position element (`pat`)
    (
        $val:expr,
        $start_idx:expr,
        [ $pat:tt $(, $($rest:tt)*)? ],
        $slot:expr,
        [ $($acc:tt)* ],
        $ok:block
    ) => {
        $crate::__xopsyml_bind_arr_mut_collect!(
            $val,
            $start_idx,
            [ $($($rest)*)? ],
            $slot + 1usize,
            [ $($acc)* ($slot, EXACT, ($pat), []), ],
            $ok
        )
    };
}

#[macro_export]
#[doc(hidden)]
macro_rules! __xopsyml_bind_arr_mut_step {
    ($val_ro:ident, $seq:ident, $indices:ident, $cursor:ident, $slot:expr, SKIP, $pat_wrapped:tt, $rest_arr:tt) => {{
        let mut __found: std::option::Option<usize> = std::option::Option::None;
        for (__i, __v) in $seq.iter().enumerate().skip($cursor) {
            if $crate::__xopsyml_eval_pat_wrapped!(__v, $pat_wrapped)
                && $crate::__xopsyml_eval_arr!($val_ro, __i + 1usize, $rest_arr)
            {
                __found = std::option::Option::Some(__i);
                break;
            }
        }
        if let std::option::Option::Some(__i) = __found {
            $indices[$slot] = __i;
            $cursor = __i + 1usize;
        } else {
            panic!("Xopsyml Core Error: Trust boundary violated in bind_arr_mut (..).");
        }
    }};
    ($val_ro:ident, $seq:ident, $indices:ident, $cursor:ident, $slot:expr, EXACT, $pat_wrapped:tt, $rest_arr:tt) => {{
        if let std::option::Option::Some(__v) = $seq.get($cursor) {
            if $crate::__xopsyml_eval_pat_wrapped!(__v, $pat_wrapped) {
                $indices[$slot] = $cursor;
                $cursor += 1usize;
            } else {
                panic!("Xopsyml Core Error: Trust boundary violated in bind_arr_mut.");
            }
        } else {
            panic!("Xopsyml Core Error: Trust boundary violated in bind_arr_mut.");
        }
    }};
}

#[macro_export]
#[doc(hidden)]
macro_rules! __xopsyml_bind_arr_mut_exec {
    (
        $val:expr,
        $start_idx:expr,
        $count:expr,
        [ $( ($slot:expr, $kind:ident, $pat_wrapped:tt, $rest_arr:tt), )+ ],
        $ok:block
    ) => {{
        const __ARR_COUNT: usize = $count;
        let mut __target_indices: [usize; __ARR_COUNT] = [0usize; __ARR_COUNT];

        // Stage 1: Resolve all element indices via immutable borrow only
        #[allow(unused_assignments)]
        {
            let __val_ro: &$crate::serde_yaml::Value = &*$val;
            let __seq = match __val_ro.as_sequence() {
                std::option::Option::Some(__s) => __s,
                std::option::Option::None => {
                    panic!("Xopsyml Core Error: Trust boundary violated in bind_arr_mut.");
                }
            };
            let mut __cursor: usize = $start_idx;
            $(
                $crate::__xopsyml_bind_arr_mut_step!(
                    __val_ro,
                    __seq,
                    __target_indices,
                    __cursor,
                    $slot,
                    $kind,
                    $pat_wrapped,
                    $rest_arr
                );
            )+
        }

        // Stage 2: Single mutable borrow -> single base pointer with full-slice provenance
        let __seq_base_ptr: *mut $crate::serde_yaml::Value = match $val.as_sequence_mut() {
            std::option::Option::Some(__seq_mut) => {
                let __seq_len = __seq_mut.len();
                for __k in 0..__ARR_COUNT {
                    if __target_indices[__k] >= __seq_len {
                        panic!("Xopsyml Core Error: Trust boundary violated in bind_arr_mut.");
                    }
                    if __k > 0 && __target_indices[__k] <= __target_indices[__k - 1] {
                        panic!(
                            "Xopsyml Aliasing Error: duplicate or non-monotonic sequence indices in focus!."
                        );
                    }
                }
                __seq_mut.as_mut_ptr()
            }
            std::option::Option::None => {
                panic!("Xopsyml Core Error: Trust boundary violated in bind_arr_mut.");
            }
        };

        // Stage 3: Materialize disjoint `&mut Value` in batch without touching `$val` again
        $crate::__xopsyml_materialize_arr_mut!(
            __seq_base_ptr,
            __target_indices,
            [ $( ($slot, $pat_wrapped), )+ ],
            $ok
        )
    }};
}

#[macro_export]
#[doc(hidden)]
macro_rules! __xopsyml_materialize_arr_mut {
    ($base_ptr:ident, $indices:ident, [], $ok:block) => { $ok };
    (
        $base_ptr:ident,
        $indices:ident,
        [ ($slot:expr, ( ? $var:ident )), $($rest:tt)* ],
        $ok:block
    ) => {{
        let __v_ref: &mut $crate::serde_yaml::Value =
            unsafe { &mut *$base_ptr.add($indices[$slot]) };
        $crate::__xopsyml_bind_pat_mut!(__v_ref, ? $var, {
            $crate::__xopsyml_materialize_arr_mut!($base_ptr, $indices, [ $($rest)* ], $ok)
        })
    }};
    (
        $base_ptr:ident,
        $indices:ident,
        [ ($slot:expr, ( $pat:tt )), $($rest:tt)* ],
        $ok:block
    ) => {{
        let __v_ref: &mut $crate::serde_yaml::Value =
            unsafe { &mut *$base_ptr.add($indices[$slot]) };
        $crate::__xopsyml_bind_pat_mut!(__v_ref, $pat, {
            $crate::__xopsyml_materialize_arr_mut!($base_ptr, $indices, [ $($rest)* ], $ok)
        })
    }};
}
