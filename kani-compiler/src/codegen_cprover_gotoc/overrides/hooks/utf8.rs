// Copyright Kani Contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Project a fresh symbolic array onto the valid UTF-8 strings of the same length.
use super::*;

pub(super) struct ProjectUtf8;

impl GotocHook for ProjectUtf8 {
    fn hook_applies(&self, _: TyCtxt, _: Instance, _: &str, _: Option<&String>) -> bool {
        unreachable!("{UNEXPECTED_CALL}")
    }

    fn handle(
        &self,
        gcx: &mut GotocCtx,
        _: Instance,
        args: Vec<Expr>,
        _: &Place,
        target: Option<BasicBlockIdx>,
        span: Span,
    ) -> Stmt {
        let loc = gcx.codegen_span_stable(span);
        let [dst, len, witness] = args.as_slice() else { unreachable!() };
        let (n, decl_n) =
            gcx.decl_temp_variable(Type::size_t(), Some(len.clone().cast_to(Type::size_t())), loc);
        let ExprValue::Symbol { identifier } = n.value() else { unreachable!() };
        let array = Type::SymbolicArray { typ: Box::new(Type::unsigned_int(8)), size: *identifier };
        let (raw, decl_raw) = gcx.decl_temp_variable(array.clone(), None, loc);
        let (index, _) = gcx.decl_temp_variable(Type::ssize_t(), None, loc);
        let limit = gcx
            .symbol_table
            .ensure("__CPROVER_max_malloc_size", |_, name| {
                GotoSymbol::static_variable(name, name, Type::size_t(), loc).with_is_extern(true)
            })
            .to_expr();
        let value = projection(raw.clone(), n.clone().cast_to(Type::ssize_t()), index);
        let witness_lhs = witness.clone().cast_to(array.clone().to_pointer()).dereference();
        let capture = Stmt::if_then_else(
            witness.clone().neq(Expr::pointer_constant(0, witness.typ().clone())),
            Stmt::assign(witness_lhs, raw, loc),
            None,
            loc,
        );
        let lhs = dst.clone().cast_to(array.to_pointer()).dereference();
        Stmt::block(
            vec![
                decl_n,
                Stmt::assume(n.le(limit), loc),
                decl_raw,
                Stmt::assign(lhs, value, loc),
                capture,
                Stmt::goto(bb_label(target.unwrap()), loc),
            ],
            loc,
        )
    }
}

fn projection(raw: Expr, n: Expr, i: Expr) -> Expr {
    let offset = |k: i32| Expr::int_constant(k, Type::ssize_t());
    let byte = |v: u8| Expr::int_constant(v, Type::unsigned_int(8));
    let inside = |d: i32| {
        if d < 0 { i.clone().ge(offset(-d)) } else { i.clone().lt(n.clone().sub(offset(d))) }
    };
    // The caller skips zero-sized arrays. Clamp every auxiliary lookup to
    // index zero when its own byte or the requested position is out of range.
    let at = |d: i32| {
        let ok = i.clone().ge(offset(0)).and(inside(0)).and(inside(d));
        raw.clone().index_array(ok.ternary(i.clone().plus(offset(d)), offset(0)))
    };
    let between = |d, lo, hi| at(d).ge(byte(lo)).and(at(d).le(byte(hi)));
    let mut covered = at(0).le(byte(0x7f));
    // RFC 3629 section 4. Enumerate each possible start relative to i.
    for (width, lo, hi) in [(2, 0xc2, 0xdf), (3, 0xe0, 0xef), (4, 0xf0, 0xf4)] {
        for back in 0..width {
            let d = -back;
            let mut valid = inside(d).and(inside(d + width - 1)).and(between(d, lo, hi));
            for k in 1..width {
                valid = valid.and(between(d + k, 0x80, 0xbf));
            }
            // Exclude overlong encodings, surrogates, and scalars above U+10FFFF.
            for (lead, min, max) in
                [(0xe0, 0xa0, 0xbf), (0xed, 0x80, 0x9f), (0xf0, 0x90, 0xbf), (0xf4, 0x80, 0x8f)]
            {
                if (lo..=hi).contains(&lead) {
                    valid = valid.and(at(d).neq(byte(lead)).or(between(d + 1, min, max)));
                }
            }
            covered = covered.or(valid);
        }
    }
    Expr::array_comprehension(raw.typ().clone(), i.clone(), covered.ternary(at(0), byte(0)))
}
