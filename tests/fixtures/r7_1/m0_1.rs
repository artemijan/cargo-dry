fn p2_b() {
    foo(A::B::w, !!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"p2");
}

fn p5_b() {
    foo(crate::x, !!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"p5");
}

fn p8_b() {
    foo(<A>::w, !!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"p8");
}

fn p11_b() {
    foo(super::w, !!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"p11");
}

fn pstruct_b() {
    foo(a::Y { b: 1 }, !!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"pstruct");
}

fn pgen_b() {
    let z: V<{ W }> = !!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"pgen";
}

fn loopvar_b() {
    foo(|p, q| q + p, !!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"loopvar");
}

fn nc_finit_b() {
    foo(A { b: !!!!!!!!!!!!!!!!!!!!!!!!!bar(!!!!!!!!!!!!!!!!!!!!!!!!!"h1"), c: 2 });
}

fn nc_where2b<T>() where Wa0: Cl, Wa1: Cl, Wa2: Cl, Wa3: Cl, Wa4: Cl, Wa5: Cl, Wa6: Cl, Wa7: Cl, Wa8: Cl, Wa9: Cl, Wa10: Cl, Wa11: Cl, Wa12: Cl, Wa13: Cl, Wa14: Cl, Wa15: Cl, Wa16: Cl, Wa17: Cl, Wa18: Cl, Wa19: Cl {}
struct nc_tuplestructb(Fa0, Fa1, Fa2, Fa3, Fa4, Fa5, Fa6, Fa7, Fa8, Fa9, Fa10, Fa11, Fa12, Fa13, Fa14, Fa15, Fa16, Fa17, Fa18, Fa19, Fa20, Fa21, Fa22, Fa23, Fa24, Fa25, Fa26, Fa27, Fa28, Fa29, Fa30, Fa31, Fa32, Fa33, Fa34, Fa35, Fa36, Fa37, Fa38, Fa39, Fa40, Fa41, Fa42, Fa43, Fa44, Fa45, Fa46, Fa47, Fa48, Fa49, Fa50, Fa51, Fa52, Fa53, Fa54, Fa55, Fa56, Fa57, Fa58, Fa59);
fn nc_guardarm_b() {
    match p(1) { x if bar(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"nc_guardarm") => 1, y => 3 }
}

impl nc_implb { fn im0() {} fn im1() {} fn im2() {} fn im3() {} fn im4() {} fn im5() {} fn im6() {} fn im7() {} fn im8() {} fn im9() {} fn im10() {} fn im11() {} }
#[foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"nc_attronfn")]
fn nc_attronfnb() {}
fn Qfnw28() { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!"W_fnw_28"); }
fn Qfnw31() { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"W_fnw_31"); }
fn Qfnw34() { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"W_fnw_34"); }
impl Qimplw22 { fn a() { foo(!!!!!!!!!!!!!!!!!!!!!!"W_implw_22"); } }
impl Qimplw25 { fn a() { foo(!!!!!!!!!!!!!!!!!!!!!!!!!"W_implw_25"); } }
impl Qimplw28 { fn a() { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!"W_implw_28"); } }
impl Qimplw31 { fn a() { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"W_implw_31"); } }
mod Qmodw23 { fn a() { foo(!!!!!!!!!!!!!!!!!!!!!!!"W_modw_23"); } }
mod Qmodw26 { fn a() { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!"W_modw_26"); } }
mod Qmodw29 { fn a() { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"W_modw_29"); } }
mod Qmodw32 { fn a() { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"W_modw_32"); } }
struct Qstructw27 { a: [u8; !!!!!!!!!!!!!!!!!!!!!!!!!!!"W_structw_27"] }
struct Qstructw30 { a: [u8; !!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"W_structw_30"] }
struct Qstructw33 { a: [u8; !!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"W_structw_33"] }
pub(crate) fn Qpubw22() { foo(!!!!!!!!!!!!!!!!!!!!!!"W_pubw_22"); }
pub(crate) fn Qpubw25() { foo(!!!!!!!!!!!!!!!!!!!!!!!!!"W_pubw_25"); }
pub(crate) fn Qpubw28() { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!"W_pubw_28"); }
pub(crate) fn Qpubw31() { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"W_pubw_31"); }
fn Qwhr20<T>() where T: A { foo(!!!!!!!!!!!!!!!!!!!!"W_whr_20"); }
fn Qwhr23<T>() where T: A { foo(!!!!!!!!!!!!!!!!!!!!!!!"W_whr_23"); }
fn Qwhr26<T>() where T: A { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!"W_whr_26"); }
fn Qwhr29<T>() where T: A { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"W_whr_29"); }
foo!(a && b || c >> d ..= e != f -> g => h :: i 'a 1.5 !!!!!!!!!!!"W_rawm_11");
foo!(a && b || c >> d ..= e != f -> g => h :: i 'a 1.5 !!!!!!!!!!!!!!"W_rawm_14");
foo!(a && b || c >> d ..= e != f -> g => h :: i 'a 1.5 !!!!!!!!!!!!!!!!!"W_rawm_17");
foo!(&&a !!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"W_rawamp_30");
foo!(&&a !!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"W_rawamp_33");
