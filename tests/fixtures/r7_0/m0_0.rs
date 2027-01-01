fn p1_a() {
    foo(A::x, !!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"p1");
}

fn p4_a() {
    foo(a::x::<u8>, !!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"p4");
}

fn p7_a() {
    foo(crate::x, !!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"p7");
}

fn p10_a() {
    foo(&A::x, !!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"p10");
}

fn pmac_a() {
    foo(x!(1), !!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"pmac");
}

fn parr_a() {
    let z: [u8; X] = !!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"parr";
}

fn fmtcap_a() {
    println!("{x}", !!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"fmtcap");
}

fn conststmt_a() {
    const X: u8 = !!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"conststmt";
}

fn nc_where_a() {
    foo(1);
}

fn nc_boundsa<Ga0: Cl, Ga1: Cl, Ga2: Cl, Ga3: Cl, Ga4: Cl, Ga5: Cl, Ga6: Cl, Ga7: Cl, Ga8: Cl, Ga9: Cl, Ga10: Cl, Ga11: Cl, Ga12: Cl, Ga13: Cl, Ga14: Cl, Ga15: Cl, Ga16: Cl, Ga17: Cl, Ga18: Cl, Ga19: Cl>() {}
enum nc_enumvara { V { ev0: u8, ev1: u8, ev2: u8, ev3: u8, ev4: u8, ev5: u8, ev6: u8, ev7: u8, ev8: u8, ev9: u8, ev10: u8, ev11: u8, ev12: u8, ev13: u8, ev14: u8, ev15: u8, ev16: u8, ev17: u8, ev18: u8, ev19: u8, }, X }
fn nc_cllist_a() {
    foo(|c0: Ca0, c1: Ca1, c2: Ca2, c3: Ca3, c4: Ca4, c5: Ca5, c6: Ca6, c7: Ca7, c8: Ca8, c9: Ca9, c10: Ca10, c11: Ca11, c12: Ca12, c13: Ca13, c14: Ca14, c15: Ca15, c16: Ca16, c17: Ca17, c18: Ca18, c19: Ca19| 1);
}

macro_rules! nc_mrbodya { ($x:expr) => { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"nc_mrbody"); } }
fn Qfnw27() { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!"W_fnw_27"); }
fn Qfnw30() { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"W_fnw_30"); }
fn Qfnw33() { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"W_fnw_33"); }
fn Qfnw36() { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"W_fnw_36"); }
impl Qimplw24 { fn a() { foo(!!!!!!!!!!!!!!!!!!!!!!!!"W_implw_24"); } }
impl Qimplw27 { fn a() { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!"W_implw_27"); } }
impl Qimplw30 { fn a() { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"W_implw_30"); } }
mod Qmodw22 { fn a() { foo(!!!!!!!!!!!!!!!!!!!!!!"W_modw_22"); } }
mod Qmodw25 { fn a() { foo(!!!!!!!!!!!!!!!!!!!!!!!!!"W_modw_25"); } }
mod Qmodw28 { fn a() { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!"W_modw_28"); } }
mod Qmodw31 { fn a() { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"W_modw_31"); } }
struct Qstructw26 { a: [u8; !!!!!!!!!!!!!!!!!!!!!!!!!!"W_structw_26"] }
struct Qstructw29 { a: [u8; !!!!!!!!!!!!!!!!!!!!!!!!!!!!!"W_structw_29"] }
struct Qstructw32 { a: [u8; !!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"W_structw_32"] }
struct Qstructw35 { a: [u8; !!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"W_structw_35"] }
pub(crate) fn Qpubw24() { foo(!!!!!!!!!!!!!!!!!!!!!!!!"W_pubw_24"); }
pub(crate) fn Qpubw27() { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!"W_pubw_27"); }
pub(crate) fn Qpubw30() { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"W_pubw_30"); }
fn Qwhr19<T>() where T: A { foo(!!!!!!!!!!!!!!!!!!!"W_whr_19"); }
fn Qwhr22<T>() where T: A { foo(!!!!!!!!!!!!!!!!!!!!!!"W_whr_22"); }
fn Qwhr25<T>() where T: A { foo(!!!!!!!!!!!!!!!!!!!!!!!!!"W_whr_25"); }
fn Qwhr28<T>() where T: A { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!"W_whr_28"); }
foo!(a && b || c >> d ..= e != f -> g => h :: i 'a 1.5 !!!!!!!!!!"W_rawm_10");
foo!(a && b || c >> d ..= e != f -> g => h :: i 'a 1.5 !!!!!!!!!!!!!"W_rawm_13");
foo!(a && b || c >> d ..= e != f -> g => h :: i 'a 1.5 !!!!!!!!!!!!!!!!"W_rawm_16");
foo!(a && b || c >> d ..= e != f -> g => h :: i 'a 1.5 !!!!!!!!!!!!!!!!!!!"W_rawm_19");
foo!(&&a !!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"W_rawamp_32");
