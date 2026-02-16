use clippy_utils::diagnostics::span_lint;
use clippy_utils::ty::implements_trait;
use rustc_hir::def::{DefKind, Res};
use rustc_hir::{Expr, ExprKind, LangItem};
use rustc_lint::{LateContext, LateLintPass};
use rustc_middle::ty::{self, ClauseKind};
use rustc_session::declare_lint_pass;
use rustc_span::sym;

declare_clippy_lint! {
    /// ### What it does
    /// Warns if `&mut _` or `Pin<&mut _>` is used as a `Future` or `IntoFuture` argument.
    #[clippy::version = "1.88.0"]
    pub REF_AS_FUTURE,
    restriction,
    "using a `Pin<&mut _>` or `&mut _` reference as a `Future`"
}

declare_lint_pass!(RefAsFuture => [REF_AS_FUTURE]);

impl<'tcx> LateLintPass<'tcx> for RefAsFuture {
    fn check_expr(&mut self, cx: &LateContext<'tcx>, expr: &'tcx Expr<'tcx>) {
        if let ExprKind::Call(func, args) = expr.kind
            && let ExprKind::Path(ref path) = func.kind
            && let Res::Def(DefKind::Fn | DefKind::AssocFn, fn_id) = cx.typeck_results().qpath_res(path, func.hir_id)
            && let Some(future_trait) = cx.tcx.lang_items().future_trait()
            && let Some(pin_did) = cx.tcx.lang_items().get(LangItem::Pin)
        {
            let into_future_trait = cx.tcx.get_diagnostic_item(sym::IntoFuture);
            let fn_sig = cx.tcx.fn_sig(fn_id).instantiate_identity().skip_binder();
            let predicates = cx.tcx.param_env(fn_id).caller_bounds();

            for (arg, param_ty) in args.iter().zip(fn_sig.inputs()) {
                // Check if the parameter is a generic type param with a Future or IntoFuture bound
                let ty::Param(param) = param_ty.kind() else {
                    continue;
                };
                let param_as_ty = param.to_ty(cx.tcx);
                let has_future_bound = predicates.iter().any(|pred| {
                    if let ClauseKind::Trait(trait_pred) = pred.kind().skip_binder()
                        && trait_pred.trait_ref.self_ty() == param_as_ty
                        && (trait_pred.trait_ref.def_id == future_trait
                            || into_future_trait == Some(trait_pred.trait_ref.def_id))
                    {
                        true
                    } else {
                        false
                    }
                });
                if !has_future_bound {
                    continue;
                }

                let arg_ty = cx.typeck_results().expr_ty(arg);
                // Check for Pin<&mut T>
                if let ty::Adt(adt, substs) = arg_ty.kind()
                    && adt.did() == pin_did
                    && let Some(inner) = substs.types().next()
                    && let ty::Ref(_, _, rustc_hir::Mutability::Mut) = inner.kind()
                {
                    span_lint(cx, REF_AS_FUTURE, arg.span, "`Pin<&mut _>` used as a `Future`");
                }
                // Check for &mut T where T: Future
                else if let ty::Ref(_, referent_ty, rustc_hir::Mutability::Mut) = arg_ty.kind()
                    && implements_trait(cx, *referent_ty, future_trait, &[])
                {
                    span_lint(cx, REF_AS_FUTURE, arg.span, "`&mut _` used as a `Future`");
                }
            }
        }
    }
}
