// =============================================================================
// Xopsyml Core Engine: The Diagnostic Prism
// "Don't parse. Recognize."
//
// Architecture: Two-Phase Pointer-Relay (Eval & Bind)
// Guaranteed Zero-Allocation, O(N) Flat AST, and Strict E0499/E0502 Evasion.
// =============================================================================

#[macro_export]
macro_rules! scope {
    ($target:expr, $pat:tt => $ok:expr) => {
        {
            let __target_ref = &$target;
            if $crate::__xopsyml_eval_pat!(__target_ref, $pat) {
                $crate::__xopsyml_bind_pat!(__target_ref, $pat, { $ok })
            }
        }
    };
    ($target:expr, $pat:tt) => {
        $crate::scope!($target, $pat => {})
    };
}

#[macro_export]
macro_rules! focus {
    ($target:expr, $pat:tt => $ok:expr) => {{
        let __target_mut = &mut $target;
        let __target_ref = &*__target_mut; // Eval phase uses immutable ref
        if $crate::__xopsyml_eval_pat!(__target_ref, $pat) {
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
macro_rules! __xopsyml_eval_map {
    ($val:expr, {}) => { $val.is_mapping() }; // 修正: Prefix Match対応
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
// Phase 2: Binding & Continuation Layer (Raw Pointer Relay & Unsafe Materialization)
// =============================================================================

// --- Immutable Binding (scope!) ---
#[macro_export]
#[doc(hidden)]
macro_rules! __xopsyml_bind_pat {
    ($val:expr, ? $var:ident, $ok:block) => { { let $var = $val; $ok } };
    ($val:expr, _, $ok:block) => { $ok };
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
    ($val:expr, { $k_pat:tt : ? $v_var:ident $(, $($rest:tt)*)? }, $ok:block) => {
        {
            let mut __target_k_ptr: *const $crate::serde_yaml::Value = std::ptr::null();
            let mut __target_v_ptr: *const $crate::serde_yaml::Value = std::ptr::null();
            if let std::option::Option::Some(__map) = $val.as_mapping() {
                for (__k, __v) in __map.iter() {
                    if $crate::__xopsyml_eval_pat!(__k, $k_pat) && $crate::__xopsyml_eval_pat!(__v, ? $v_var) {
                        __target_k_ptr = __k as *const _;
                        __target_v_ptr = __v as *const _;
                        break;
                    }
                }
            }
            if !__target_k_ptr.is_null() && !__target_v_ptr.is_null() {
                let __k_ref = unsafe { &*__target_k_ptr };
                let __v_ref = unsafe { &*__target_v_ptr };
                $crate::__xopsyml_bind_pat!(__k_ref, $k_pat, {
                    $crate::__xopsyml_bind_pat!(__v_ref, ? $v_var, {
                        $crate::__xopsyml_bind_map!($val, { $($($rest)*)? }, $ok)
                    })
                })
            } else {
                panic!("Xopsyml Internal Error: Trust boundary violated in bind_map.");
            }
        }
    };
    ($val:expr, { $k_pat:tt : $v_pat:tt $(, $($rest:tt)*)? }, $ok:block) => {
        {
            let mut __target_k_ptr: *const $crate::serde_yaml::Value = std::ptr::null();
            let mut __target_v_ptr: *const $crate::serde_yaml::Value = std::ptr::null();
            if let std::option::Option::Some(__map) = $val.as_mapping() {
                for (__k, __v) in __map.iter() {
                    if $crate::__xopsyml_eval_pat!(__k, $k_pat) && $crate::__xopsyml_eval_pat!(__v, $v_pat) {
                        __target_k_ptr = __k as *const _;
                        __target_v_ptr = __v as *const _;
                        break;
                    }
                }
            }
            if !__target_k_ptr.is_null() && !__target_v_ptr.is_null() {
                let __k_ref = unsafe { &*__target_k_ptr };
                let __v_ref = unsafe { &*__target_v_ptr };
                $crate::__xopsyml_bind_pat!(__k_ref, $k_pat, {
                    $crate::__xopsyml_bind_pat!(__v_ref, $v_pat, {
                        $crate::__xopsyml_bind_map!($val, { $($($rest)*)? }, $ok)
                    })
                })
            } else {
                panic!("Xopsyml Internal Error: Trust boundary violated in bind_map.");
            }
        }
    };
}

#[macro_export]
#[doc(hidden)]
macro_rules! __xopsyml_bind_arr {
    ($val:expr, $idx:expr, [], $ok:block) => { $ok };
    ($val:expr, $idx:expr, [ .. ], $ok:block) => { $ok };
    ($val:expr, $idx:expr, [ .. , ? $var:ident $(, $($rest:tt)*)? ], $ok:block) => {
        {
            let mut __target_idx: std::option::Option<usize> = std::option::Option::None;
            let mut __target_ptr: *const $crate::serde_yaml::Value = std::ptr::null();
            if let std::option::Option::Some(__seq) = $val.as_sequence() {
                for (__i, __v) in __seq.iter().enumerate().skip($idx) {
                    if $crate::__xopsyml_eval_pat!(__v, ? $var) && $crate::__xopsyml_eval_arr!($val, __i + 1usize, [ $($($rest)*)? ]) {
                        __target_idx = std::option::Option::Some(__i);
                        __target_ptr = __v as *const _;
                        break;
                    }
                }
            }
            if let (std::option::Option::Some(__i), false) = (__target_idx, __target_ptr.is_null()) {
                let __v_ref = unsafe { &*__target_ptr };
                $crate::__xopsyml_bind_pat!(__v_ref, ? $var, {
                    $crate::__xopsyml_bind_arr!($val, __i + 1usize, [ $($($rest)*)? ], $ok)
                })
            } else {
                panic!("Xopsyml Internal Error: Trust boundary violated in bind_arr (..).");
            }
        }
    };
    ($val:expr, $idx:expr, [ .. , $pat:tt $(, $($rest:tt)*)? ], $ok:block) => {
        {
            let mut __target_idx: std::option::Option<usize> = std::option::Option::None;
            let mut __target_ptr: *const $crate::serde_yaml::Value = std::ptr::null();
            if let std::option::Option::Some(__seq) = $val.as_sequence() {
                for (__i, __v) in __seq.iter().enumerate().skip($idx) {
                    if $crate::__xopsyml_eval_pat!(__v, $pat) && $crate::__xopsyml_eval_arr!($val, __i + 1usize, [ $($($rest)*)? ]) {
                        __target_idx = std::option::Option::Some(__i);
                        __target_ptr = __v as *const _;
                        break;
                    }
                }
            }
            if let (std::option::Option::Some(__i), false) = (__target_idx, __target_ptr.is_null()) {
                let __v_ref = unsafe { &*__target_ptr };
                $crate::__xopsyml_bind_pat!(__v_ref, $pat, {
                    $crate::__xopsyml_bind_arr!($val, __i + 1usize, [ $($($rest)*)? ], $ok)
                })
            } else {
                panic!("Xopsyml Internal Error: Trust boundary violated in bind_arr (..).");
            }
        }
    };
    ($val:expr, $idx:expr, [ ? $var:ident $(, $($rest:tt)*)? ], $ok:block) => {
        {
            let mut __target_ptr: *const $crate::serde_yaml::Value = std::ptr::null();
            if let std::option::Option::Some(__seq) = $val.as_sequence() {
                if let std::option::Option::Some(__v) = __seq.get($idx) {
                    if $crate::__xopsyml_eval_pat!(__v, ? $var) {
                        __target_ptr = __v as *const _;
                    }
                }
            }
            if !__target_ptr.is_null() {
                let __v_ref = unsafe { &*__target_ptr };
                $crate::__xopsyml_bind_pat!(__v_ref, ? $var, {
                    $crate::__xopsyml_bind_arr!($val, $idx + 1usize, [ $($($rest)*)? ], $ok)
                })
            } else {
                panic!("Xopsyml Internal Error: Trust boundary violated in bind_arr.");
            }
        }
    };
    ($val:expr, $idx:expr, [ $pat:tt $(, $($rest:tt)*)? ], $ok:block) => {
        {
            let mut __target_ptr: *const $crate::serde_yaml::Value = std::ptr::null();
            if let std::option::Option::Some(__seq) = $val.as_sequence() {
                if let std::option::Option::Some(__v) = __seq.get($idx) {
                    if $crate::__xopsyml_eval_pat!(__v, $pat) {
                        __target_ptr = __v as *const _;
                    }
                }
            }
            if !__target_ptr.is_null() {
                let __v_ref = unsafe { &*__target_ptr };
                $crate::__xopsyml_bind_pat!(__v_ref, $pat, {
                    $crate::__xopsyml_bind_arr!($val, $idx + 1usize, [ $($($rest)*)? ], $ok)
                })
            } else {
                panic!("Xopsyml Internal Error: Trust boundary violated in bind_arr.");
            }
        }
    };
}

// --- Mutable Surgery Binding (focus!) ---
#[macro_export]
#[doc(hidden)]
macro_rules! __xopsyml_bind_pat_mut {
    ($val:expr, ? $var:ident, $ok:block) => { { let $var = $val; $ok } };
    ($val:expr, _, $ok:block) => { $ok };
    ($val:expr, { $($map_tt:tt)* }, $ok:block) => { $crate::__xopsyml_bind_map_mut!($val, { $($map_tt)* }, $ok) };
    ($val:expr, [ $($arr_tt:tt)* ], $ok:block) => { $crate::__xopsyml_bind_arr_mut!($val, 0usize, [ $($arr_tt)* ], $ok) };
    ($val:expr, true, $ok:block) => { $ok };
    ($val:expr, false, $ok:block) => { $ok };
    ($val:expr, null, $ok:block) => { $ok };
    ($val:expr, $lit:literal, $ok:block) => { $ok };
    ($val:expr, $ident:ident, $ok:block) => { $ok };
}

#[macro_export]
#[doc(hidden)]
macro_rules! __xopsyml_bind_map_mut {
    ($val:expr, {}, $ok:block) => { $ok };
    ($val:expr, { $k_pat:tt : ? $v_var:ident $(, $($rest:tt)*)? }, $ok:block) => {
        {
            let mut __target_k_ptr: *const $crate::serde_yaml::Value = std::ptr::null();
            // Phase A: Immutable Evaluation to evade E0502
            if let std::option::Option::Some(__map) = $val.as_mapping() {
                for (__k, __v) in __map.iter() {
                    if $crate::__xopsyml_eval_pat!(__k, $k_pat) && $crate::__xopsyml_eval_pat!(__v, ? $v_var) {
                        __target_k_ptr = __k as *const _;
                        break;
                    }
                }
            }
            // Phase B: Mutable Extraction
            let mut __target_v_ptr: *mut $crate::serde_yaml::Value = std::ptr::null_mut();
            if !__target_k_ptr.is_null() {
                if let std::option::Option::Some(__map_mut) = $val.as_mapping_mut() {
                    let __k_ref = unsafe { &*__target_k_ptr };
                    if let std::option::Option::Some(__v_mut) = __map_mut.get_mut(__k_ref) {
                        __target_v_ptr = __v_mut as *mut _;
                    }
                }
            }
            // Phase C: Continuation
            if !__target_k_ptr.is_null() && !__target_v_ptr.is_null() {
                let __k_ref = unsafe { &*__target_k_ptr };
                let __v_ref = unsafe { &mut *__target_v_ptr };
                $crate::__xopsyml_bind_pat!(__k_ref, $k_pat, {
                    $crate::__xopsyml_bind_pat_mut!(__v_ref, ? $v_var, {
                        $crate::__xopsyml_bind_map_mut!($val, { $($($rest)*)? }, $ok)
                    })
                })
            } else {
                panic!("Xopsyml Core Error: Trust boundary violated in bind_map_mut.");
            }
        }
    };
    ($val:expr, { $k_pat:tt : $v_pat:tt $(, $($rest:tt)*)? }, $ok:block) => {
        {
            let mut __target_k_ptr: *const $crate::serde_yaml::Value = std::ptr::null();
            if let std::option::Option::Some(__map) = $val.as_mapping() {
                for (__k, __v) in __map.iter() {
                    if $crate::__xopsyml_eval_pat!(__k, $k_pat) && $crate::__xopsyml_eval_pat!(__v, $v_pat) {
                        __target_k_ptr = __k as *const _;
                        break;
                    }
                }
            }
            let mut __target_v_ptr: *mut $crate::serde_yaml::Value = std::ptr::null_mut();
            if !__target_k_ptr.is_null() {
                if let std::option::Option::Some(__map_mut) = $val.as_mapping_mut() {
                    let __k_ref = unsafe { &*__target_k_ptr };
                    if let std::option::Option::Some(__v_mut) = __map_mut.get_mut(__k_ref) {
                        __target_v_ptr = __v_mut as *mut _;
                    }
                }
            }
            if !__target_k_ptr.is_null() && !__target_v_ptr.is_null() {
                let __k_ref = unsafe { &*__target_k_ptr };
                let __v_ref = unsafe { &mut *__target_v_ptr };
                $crate::__xopsyml_bind_pat!(__k_ref, $k_pat, {
                    $crate::__xopsyml_bind_pat_mut!(__v_ref, $v_pat, {
                        $crate::__xopsyml_bind_map_mut!($val, { $($($rest)*)? }, $ok)
                    })
                })
            } else {
                panic!("Xopsyml Core Error: Trust boundary violated in bind_map_mut.");
            }
        }
    };
}

#[macro_export]
#[doc(hidden)]
macro_rules! __xopsyml_bind_arr_mut {
    ($val:expr, $idx:expr, [], $ok:block) => { $ok };
    ($val:expr, $idx:expr, [ .. ], $ok:block) => { $ok };
    ($val:expr, $idx:expr, [ .. , ? $var:ident $(, $($rest:tt)*)? ], $ok:block) => {
        {
            let mut __target_idx: std::option::Option<usize> = std::option::Option::None;
            if let std::option::Option::Some(__seq) = $val.as_sequence() {
                for (__i, __v) in __seq.iter().enumerate().skip($idx) {
                    if $crate::__xopsyml_eval_pat!(__v, ? $var) && $crate::__xopsyml_eval_arr!($val, __i + 1usize, [ $($($rest)*)? ]) {
                        __target_idx = std::option::Option::Some(__i);
                        break;
                    }
                }
            }
            let mut __target_ptr: *mut $crate::serde_yaml::Value = std::ptr::null_mut();
            if let std::option::Option::Some(__i) = __target_idx {
                if let std::option::Option::Some(__seq_mut) = $val.as_sequence_mut() {
                    if let std::option::Option::Some(__v_mut) = __seq_mut.get_mut(__i) {
                        __target_ptr = __v_mut as *mut _;
                    }
                }
            }
            if let (std::option::Option::Some(__i), false) = (__target_idx, __target_ptr.is_null()) {
                let __v_ref = unsafe { &mut *__target_ptr };
                $crate::__xopsyml_bind_pat_mut!(__v_ref, ? $var, {
                    $crate::__xopsyml_bind_arr_mut!($val, __i + 1usize, [ $($($rest)*)? ], $ok)
                })
            } else {
                panic!("Xopsyml Core Error: Trust boundary violated in bind_arr_mut (..).");
            }
        }
    };
    ($val:expr, $idx:expr, [ .. , $pat:tt $(, $($rest:tt)*)? ], $ok:block) => {
        {
            let mut __target_idx: std::option::Option<usize> = std::option::Option::None;
            if let std::option::Option::Some(__seq) = $val.as_sequence() {
                for (__i, __v) in __seq.iter().enumerate().skip($idx) {
                    if $crate::__xopsyml_eval_pat!(__v, $pat) && $crate::__xopsyml_eval_arr!($val, __i + 1usize, [ $($($rest)*)? ]) {
                        __target_idx = std::option::Option::Some(__i);
                        break;
                    }
                }
            }
            let mut __target_ptr: *mut $crate::serde_yaml::Value = std::ptr::null_mut();
            if let std::option::Option::Some(__i) = __target_idx {
                if let std::option::Option::Some(__seq_mut) = $val.as_sequence_mut() {
                    if let std::option::Option::Some(__v_mut) = __seq_mut.get_mut(__i) {
                        __target_ptr = __v_mut as *mut _;
                    }
                }
            }
            if let (std::option::Option::Some(__i), false) = (__target_idx, __target_ptr.is_null()) {
                let __v_ref = unsafe { &mut *__target_ptr };
                $crate::__xopsyml_bind_pat_mut!(__v_ref, $pat, {
                    $crate::__xopsyml_bind_arr_mut!($val, __i + 1usize, [ $($($rest)*)? ], $ok)
                })
            } else {
                panic!("Xopsyml Core Error: Trust boundary violated in bind_arr_mut (..).");
            }
        }
    };
    ($val:expr, $idx:expr, [ ? $var:ident $(, $($rest:tt)*)? ], $ok:block) => {
        {
            let mut __target_ptr: *mut $crate::serde_yaml::Value = std::ptr::null_mut();
            let mut __matched = false;
            if let std::option::Option::Some(__seq) = $val.as_sequence() {
                if let std::option::Option::Some(__v) = __seq.get($idx) {
                    if $crate::__xopsyml_eval_pat!(__v, ? $var) {
                        __matched = true;
                    }
                }
            }
            if __matched {
                if let std::option::Option::Some(__seq_mut) = $val.as_sequence_mut() {
                    if let std::option::Option::Some(__v_mut) = __seq_mut.get_mut($idx) {
                        __target_ptr = __v_mut as *mut _;
                    }
                }
            }
            if !__target_ptr.is_null() {
                let __v_ref = unsafe { &mut *__target_ptr };
                $crate::__xopsyml_bind_pat_mut!(__v_ref, ? $var, {
                    $crate::__xopsyml_bind_arr_mut!($val, $idx + 1usize, [ $($($rest)*)? ], $ok)
                })
            } else {
                panic!("Xopsyml Core Error: Trust boundary violated in bind_arr_mut.");
            }
        }
    };
    ($val:expr, $idx:expr, [ $pat:tt $(, $($rest:tt)*)? ], $ok:block) => {
        {
            let mut __target_ptr: *mut $crate::serde_yaml::Value = std::ptr::null_mut();
            let mut __matched = false;
            if let std::option::Option::Some(__seq) = $val.as_sequence() {
                if let std::option::Option::Some(__v) = __seq.get($idx) {
                    if $crate::__xopsyml_eval_pat!(__v, $pat) {
                        __matched = true;
                    }
                }
            }
            if __matched {
                if let std::option::Option::Some(__seq_mut) = $val.as_sequence_mut() {
                    if let std::option::Option::Some(__v_mut) = __seq_mut.get_mut($idx) {
                        __target_ptr = __v_mut as *mut _;
                    }
                }
            }
            if !__target_ptr.is_null() {
                let __v_ref = unsafe { &mut *__target_ptr };
                $crate::__xopsyml_bind_pat_mut!(__v_ref, $pat, {
                    $crate::__xopsyml_bind_arr_mut!($val, $idx + 1usize, [ $($($rest)*)? ], $ok)
                })
            } else {
                panic!("Xopsyml Core Error: Trust boundary violated in bind_arr_mut.");
            }
        }
    };
}
