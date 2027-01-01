//! Type-safe compile-time `#[derive(Pack)]` macro for `pack-kit`.
//!
//! Strictly enforces the Anti-Stringly-Typed Systems Law: string literals in `#[pack(...)]`
//! attributes are rejected with a compile-time error. Only typed identifiers or enum paths
//! (`#[pack(auto)]`, `#[pack(speed)]`, `#[pack(density)]`, or `#[pack(policy = PackPolicy::Auto)]`)
//! are accepted.

use proc_macro::TokenStream;
use quote::{format_ident, quote};
use syn::{
    Data, DeriveInput, Expr, ExprLit, Fields, GenericArgument, Lit, Meta, PathArguments, Type,
    parse_macro_input,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum MacroPolicy {
    Auto,
    Speed,
    Density,
}

#[derive(Clone)]
enum FieldKind {
    Bool,
    Bounded(u64),
}

struct FieldSpec {
    ident: syn::Ident,
    kind: FieldKind,
    radix: u64,
    bits: u32,
}

fn parse_policy(input: &DeriveInput) -> Result<MacroPolicy, syn::Error> {
    let mut policy = MacroPolicy::Auto;

    for attr in &input.attrs {
        if !attr.path().is_ident("pack") {
            continue;
        }
        attr.parse_nested_meta(|meta| {
            if meta.path.is_ident("auto") {
                policy = MacroPolicy::Auto;
                Ok(())
            } else if meta.path.is_ident("speed") {
                policy = MacroPolicy::Speed;
                Ok(())
            } else if meta.path.is_ident("density") {
                policy = MacroPolicy::Density;
                Ok(())
            } else if meta.path.is_ident("policy") {
                let value = meta.value()?;
                let expr: Expr = value.parse()?;
                if let Expr::Lit(ExprLit {
                    lit: Lit::Str(_), ..
                }) = expr
                {
                    return Err(syn::Error::new_spanned(
                        expr,
                        "string literals are forbidden in #[pack(...)]; use typed symbols: #[pack(auto)], #[pack(speed)], #[pack(density)], or #[pack(policy = PackPolicy::Auto)]",
                    ));
                }
                if let Expr::Path(expr_path) = expr {
                    let last = expr_path
                        .path
                        .segments
                        .last()
                        .map(|s| s.ident.to_string())
                        .unwrap_or_default();
                    match last.as_str() {
                        "Auto" => {
                            policy = MacroPolicy::Auto;
                            Ok(())
                        }
                        "Speed" => {
                            policy = MacroPolicy::Speed;
                            Ok(())
                        }
                        "Density" => {
                            policy = MacroPolicy::Density;
                            Ok(())
                        }
                        _ => Err(syn::Error::new_spanned(
                            expr_path,
                            "expected PackPolicy::Auto, PackPolicy::Speed, or PackPolicy::Density",
                        )),
                    }
                } else {
                    Err(syn::Error::new_spanned(
                        expr,
                        "expected typed PackPolicy variant path (e.g., PackPolicy::Auto)",
                    ))
                }
            } else {
                // Also explicitly catch bare string literal like #[pack("auto")]
                Err(syn::Error::new_spanned(
                    meta.path,
                    "unknown #[pack(...)] option; use #[pack(auto)], #[pack(speed)], #[pack(density)], or #[pack(policy = PackPolicy::Auto)]",
                ))
            }
        })?;

        // Check for #[pack = "..."] form explicitly
        if let Meta::NameValue(nv) = &attr.meta {
            return Err(syn::Error::new_spanned(
                nv,
                "string literals are forbidden in #[pack(...)]; use #[pack(auto)], #[pack(speed)], or #[pack(density)]",
            ));
        }
    }

    Ok(policy)
}

fn parse_field_kind(ty: &Type) -> Result<(FieldKind, u64), syn::Error> {
    if let Type::Path(tp) = ty
        && let Some(seg) = tp.path.segments.last()
    {
        if seg.ident == "bool" {
            return Ok((FieldKind::Bool, 2));
        }
        if seg.ident == "Bounded"
            && let PathArguments::AngleBracketed(args) = &seg.arguments
            && let Some(GenericArgument::Const(Expr::Lit(ExprLit {
                lit: Lit::Int(lit_int),
                ..
            }))) = args.args.first()
        {
            let max_val: u64 = lit_int.base10_parse()?;
            if max_val < 2 {
                return Err(syn::Error::new_spanned(
                    lit_int,
                    "Bounded<MAX> requires MAX >= 2",
                ));
            }
            return Ok((FieldKind::Bounded(max_val), max_val));
        }
    }
    Err(syn::Error::new_spanned(
        ty,
        "#[derive(Pack)] only supports `bool` and `Bounded<CONST_INT>` fields",
    ))
}

fn bytes_for_bits(bits: u32) -> usize {
    (bits as usize).div_ceil(8).max(1)
}

fn bytes_for_states(states: u128) -> usize {
    let max_val = states.saturating_sub(1);
    let bits = if max_val == 0 {
        1
    } else {
        128 - max_val.leading_zeros()
    };
    bytes_for_bits(bits)
}

fn carrier_ident(bytes: usize) -> proc_macro2::TokenStream {
    match bytes {
        1 => quote!(::pack_kit::Carrier1),
        2 => quote!(::pack_kit::Carrier2),
        3 => quote!(::pack_kit::Carrier3),
        4 => quote!(::pack_kit::Carrier4),
        5 => quote!(::pack_kit::Carrier5),
        6 => quote!(::pack_kit::Carrier6),
        7 => quote!(::pack_kit::Carrier7),
        8 => quote!(::pack_kit::Carrier8),
        _ => unreachable!(),
    }
}

/// Derives a compact `Packed<Name>` carrier type and `Packable` implementation.
#[proc_macro_derive(Pack, attributes(pack))]
pub fn derive_pack(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    match expand_pack(&input) {
        Ok(ts) => ts.into(),
        Err(err) => err.to_compile_error().into(),
    }
}

fn expand_pack(input: &DeriveInput) -> Result<proc_macro2::TokenStream, syn::Error> {
    let policy = parse_policy(input)?;
    let struct_ident = &input.ident;
    let vis = &input.vis;
    let packed_ident = format_ident!("Packed{}", struct_ident);

    let named = match &input.data {
        Data::Struct(ds) => match &ds.fields {
            Fields::Named(fields) => &fields.named,
            _ => {
                return Err(syn::Error::new_spanned(
                    input,
                    "#[derive(Pack)] requires a struct with named fields",
                ));
            }
        },
        _ => {
            return Err(syn::Error::new_spanned(
                input,
                "#[derive(Pack)] only supports structs",
            ));
        }
    };

    if named.is_empty() {
        return Err(syn::Error::new_spanned(
            input,
            "#[derive(Pack)] requires at least one field",
        ));
    }

    let mut fields = Vec::with_capacity(named.len());
    let mut bit_sum: u32 = 0;
    let mut state_prod: u128 = 1;

    for f in named {
        let ident = f.ident.clone().expect("named field");
        let (kind, radix) = parse_field_kind(&f.ty)?;
        let bits = u64::BITS - (radix - 1).leading_zeros();
        bit_sum = bit_sum
            .checked_add(bits)
            .ok_or_else(|| syn::Error::new_spanned(f, "total bit width overflow"))?;
        state_prod = state_prod
            .checked_mul(radix as u128)
            .ok_or_else(|| syn::Error::new_spanned(f, "total state product exceeds u128 range"))?;
        fields.push(FieldSpec {
            ident,
            kind,
            radix,
            bits,
        });
    }

    let max_u64_states: u128 = (u64::MAX as u128) + 1;
    let speed_fits = bit_sum <= 64;
    let density_fits = state_prod <= max_u64_states;

    if !speed_fits && !density_fits {
        return Err(syn::Error::new_spanned(
            input,
            "packed struct exceeds 64-bit carrier capacity",
        ));
    }

    let speed_bytes = if speed_fits {
        bytes_for_bits(bit_sum)
    } else {
        usize::MAX
    };
    let density_bytes = if density_fits {
        bytes_for_states(state_prod)
    } else {
        usize::MAX
    };

    let use_density = match policy {
        MacroPolicy::Speed => {
            if !speed_fits {
                return Err(syn::Error::new_spanned(
                    input,
                    "#[pack(speed)] exceeds 64 bits; use #[pack(density)] or #[pack(auto)]",
                ));
            }
            false
        }
        MacroPolicy::Density => true,
        MacroPolicy::Auto => density_bytes < speed_bytes,
    };

    let carrier_bytes = if use_density {
        density_bytes
    } else {
        speed_bytes
    };
    let carrier_ty = carrier_ident(carrier_bytes);
    let total_states_u64: u64 = if use_density {
        if state_prod > u64::MAX as u128 {
            u64::MAX
        } else {
            state_prod as u64
        }
    } else if bit_sum == 64 {
        u64::MAX
    } else {
        1u64 << bit_sum
    };
    let is_mixed_radix = use_density;

    let mut getters = Vec::new();
    let mut setters = Vec::new();
    let mut pack_exprs = Vec::new();
    let mut unpack_fields = Vec::new();
    let mut validate_checks = Vec::new();

    if use_density {
        let use_u32_math = state_prod <= u32::MAX as u128;
        let mut stride: u64 = 1;
        for f in &fields {
            let fid = &f.ident;
            let setter_id = format_ident!("set_{}", fid);
            let radix = f.radix;
            let cur_stride = stride;
            let cur_stride_u32 = cur_stride as u32;
            let radix_u32 = radix as u32;

            match f.kind {
                FieldKind::Bool => {
                    if use_u32_math {
                        getters.push(quote! {
                            #[inline(always)]
                            pub fn #fid(self) -> bool {
                                ::pack_kit::math::extract_radix_u32::<#cur_stride_u32, 2>(
                                    ::pack_kit::Carrier::to_u64(self.0) as u32
                                ) != 0
                            }
                        });
                        setters.push(quote! {
                            #[inline(always)]
                            pub fn #setter_id(&mut self, val: bool) {
                                let raw = ::pack_kit::Carrier::to_u64(self.0) as u32;
                                let old_v = ::pack_kit::math::extract_radix_u32::<#cur_stride_u32, 2>(raw);
                                let updated = ::pack_kit::math::delta_splice_u32::<#cur_stride_u32>(
                                    raw,
                                    old_v,
                                    val as u32,
                                );
                                self.0 = ::pack_kit::Carrier::from_u64_trunc(updated as u64);
                            }
                        });
                    } else {
                        getters.push(quote! {
                            #[inline(always)]
                            pub fn #fid(self) -> bool {
                                ::pack_kit::math::extract_radix_u64::<#cur_stride, 2>(
                                    ::pack_kit::Carrier::to_u64(self.0)
                                ) != 0
                            }
                        });
                        setters.push(quote! {
                            #[inline(always)]
                            pub fn #setter_id(&mut self, val: bool) {
                                let raw = ::pack_kit::Carrier::to_u64(self.0);
                                let old_v = ::pack_kit::math::extract_radix_u64::<#cur_stride, 2>(raw);
                                let updated = ::pack_kit::math::delta_splice_u64::<#cur_stride>(
                                    raw,
                                    old_v,
                                    val as u64,
                                );
                                self.0 = ::pack_kit::Carrier::from_u64_trunc(updated);
                            }
                        });
                    }
                    pack_exprs.push(quote! {
                        acc += (self.#fid as u64) * #cur_stride;
                    });
                    unpack_fields.push(quote! { #fid: packed.#fid() });
                }
                FieldKind::Bounded(max_v) => {
                    if use_u32_math {
                        getters.push(quote! {
                            #[inline(always)]
                            pub fn #fid(self) -> ::pack_kit::Bounded<#max_v> {
                                let v = ::pack_kit::math::extract_radix_u32::<#cur_stride_u32, #radix_u32>(
                                    ::pack_kit::Carrier::to_u64(self.0) as u32
                                ) as u64;
                                // SAFETY: `extract_radix_u32` returns `v % #radix_u32 < #max_v`.
                                unsafe { ::pack_kit::Bounded::<#max_v>::new_unchecked(v) }
                            }
                        });
                        setters.push(quote! {
                            #[inline(always)]
                            pub fn #setter_id(&mut self, val: ::pack_kit::Bounded<#max_v>) {
                                let raw = ::pack_kit::Carrier::to_u64(self.0) as u32;
                                let old_v = ::pack_kit::math::extract_radix_u32::<#cur_stride_u32, #radix_u32>(raw);
                                let updated = ::pack_kit::math::delta_splice_u32::<#cur_stride_u32>(
                                    raw,
                                    old_v,
                                    val.get() as u32,
                                );
                                self.0 = ::pack_kit::Carrier::from_u64_trunc(updated as u64);
                            }
                        });
                    } else {
                        getters.push(quote! {
                            #[inline(always)]
                            pub fn #fid(self) -> ::pack_kit::Bounded<#max_v> {
                                let v = ::pack_kit::math::extract_radix_u64::<#cur_stride, #radix>(
                                    ::pack_kit::Carrier::to_u64(self.0)
                                );
                                // SAFETY: `extract_radix_u64` returns `v % #radix < #max_v`.
                                unsafe { ::pack_kit::Bounded::<#max_v>::new_unchecked(v) }
                            }
                        });
                        setters.push(quote! {
                            #[inline(always)]
                            pub fn #setter_id(&mut self, val: ::pack_kit::Bounded<#max_v>) {
                                let raw = ::pack_kit::Carrier::to_u64(self.0);
                                let old_v = ::pack_kit::math::extract_radix_u64::<#cur_stride, #radix>(raw);
                                let updated = ::pack_kit::math::delta_splice_u64::<#cur_stride>(
                                    raw,
                                    old_v,
                                    val.get(),
                                );
                                self.0 = ::pack_kit::Carrier::from_u64_trunc(updated);
                            }
                        });
                    }
                    pack_exprs.push(quote! {
                        acc += self.#fid.get() * #cur_stride;
                    });
                    unpack_fields.push(quote! { #fid: packed.#fid() });
                }
            }
            stride = stride.saturating_mul(radix);
        }

        if state_prod <= u64::MAX as u128 {
            validate_checks.push(quote! {
                if raw_u64 >= #total_states_u64 {
                    return ::core::result::Result::Err(::pack_kit::PackError::InvalidCarrierState {
                        raw: raw_u64,
                        total_states: #total_states_u64,
                    });
                }
            });
        }
    } else {
        let mut shift: u32 = 0;
        for f in &fields {
            let fid = &f.ident;
            let setter_id = format_ident!("set_{}", fid);
            let mask: u64 = if f.bits == 64 {
                u64::MAX
            } else {
                (1u64 << f.bits) - 1
            };
            let cur_shift = shift;

            match f.kind {
                FieldKind::Bool => {
                    getters.push(quote! {
                        #[inline(always)]
                        pub fn #fid(self) -> bool {
                            ::pack_kit::math::extract_bits_u64::<#cur_shift, 1>(
                                ::pack_kit::Carrier::to_u64(self.0)
                            ) != 0
                        }
                    });
                    setters.push(quote! {
                        #[inline(always)]
                        pub fn #setter_id(&mut self, val: bool) {
                            let raw = ::pack_kit::Carrier::to_u64(self.0);
                            let updated = ::pack_kit::math::splice_bits_u64::<#cur_shift, 1>(
                                raw,
                                val as u64,
                            );
                            self.0 = ::pack_kit::Carrier::from_u64_trunc(updated);
                        }
                    });
                    pack_exprs.push(quote! {
                        acc |= (self.#fid as u64) << #cur_shift;
                    });
                    unpack_fields.push(quote! { #fid: packed.#fid() });
                }
                FieldKind::Bounded(max_v) => {
                    getters.push(quote! {
                        #[inline(always)]
                        pub fn #fid(self) -> ::pack_kit::Bounded<#max_v> {
                            let v = ::pack_kit::math::extract_bits_u64::<#cur_shift, #mask>(
                                ::pack_kit::Carrier::to_u64(self.0)
                            );
                            // SAFETY: `try_from_raw` and `pack()` guarantee every bit-field is `< #max_v`.
                            unsafe { ::pack_kit::Bounded::<#max_v>::new_unchecked(v) }
                        }
                    });
                    setters.push(quote! {
                        #[inline(always)]
                        pub fn #setter_id(&mut self, val: ::pack_kit::Bounded<#max_v>) {
                            let raw = ::pack_kit::Carrier::to_u64(self.0);
                            let updated = ::pack_kit::math::splice_bits_u64::<#cur_shift, #mask>(
                                raw,
                                val.get(),
                            );
                            self.0 = ::pack_kit::Carrier::from_u64_trunc(updated);
                        }
                    });
                    pack_exprs.push(quote! {
                        acc |= self.#fid.get() << #cur_shift;
                    });
                    unpack_fields.push(quote! { #fid: packed.#fid() });
                    validate_checks.push(quote! {
                        let fv = ::pack_kit::math::extract_bits_u64::<#cur_shift, #mask>(raw_u64);
                        if fv >= #max_v {
                            return ::core::result::Result::Err(::pack_kit::PackError::ValueOutOfBounds {
                                value: fv,
                                max_exclusive: #max_v,
                            });
                        }
                    });
                }
            }
            shift += f.bits;
        }
        if bit_sum < 64 {
            let valid_mask: u64 = (1u64 << bit_sum) - 1;
            validate_checks.push(quote! {
                if (raw_u64 & !#valid_mask) != 0 {
                    return ::core::result::Result::Err(::pack_kit::PackError::InvalidCarrierState {
                        raw: raw_u64,
                        total_states: #total_states_u64,
                    });
                }
            });
        }
    }

    Ok(quote! {
        /// Compact packed carrier generated by `#[derive(Pack)]`.
        #[repr(transparent)]
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        #vis struct #packed_ident(#carrier_ty);

        impl #packed_ident {
            /// Total number of valid encoded states.
            pub const TOTAL_STATES: u64 = #total_states_u64;
            /// Exact serialized byte width of this carrier.
            pub const CARRIER_BYTES: usize = <#carrier_ty as ::pack_kit::Carrier>::BYTES;
            /// `true` if Mixed-Radix encoding was selected; `false` if bit-aligned shift/mask was selected.
            pub const IS_MIXED_RADIX: bool = #is_mixed_radix;

            /// Validates an untrusted raw carrier value once at the boundary.
            #[inline]
            pub fn try_from_raw(raw: #carrier_ty) -> ::core::result::Result<Self, ::pack_kit::PackError> {
                let raw_u64 = ::pack_kit::Carrier::to_u64(raw);
                #(#validate_checks)*
                ::core::result::Result::Ok(Self(raw))
            }

            /// Wraps a raw carrier without boundary validation.
            ///
            /// # Safety
            /// The caller must guarantee `raw` encodes valid in-range field values.
            #[inline(always)]
            pub const unsafe fn from_raw_unchecked(raw: #carrier_ty) -> Self {
                Self(raw)
            }

            /// Returns the underlying raw carrier value.
            #[inline(always)]
            pub const fn into_raw(self) -> #carrier_ty {
                self.0
            }

            #(#getters)*
            #(#setters)*
        }

        impl ::pack_kit::Packable for #struct_ident {
            type Packed = #packed_ident;
            const TOTAL_STATES: u64 = #total_states_u64;
            const CARRIER_BYTES: usize = <#carrier_ty as ::pack_kit::Carrier>::BYTES;

            #[inline(always)]
            fn pack(self) -> Self::Packed {
                let mut acc: u64 = 0;
                #(#pack_exprs)*
                #packed_ident(::pack_kit::Carrier::from_u64_trunc(acc))
            }

            #[inline(always)]
            fn unpack(packed: Self::Packed) -> Self {
                Self {
                    #(#unpack_fields),*
                }
            }
        }
    })
}
