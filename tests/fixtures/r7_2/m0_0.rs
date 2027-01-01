fn p3_a() {
    foo(Self::x, !!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"p3");
}

fn p6_a() {
    foo(a::x, !!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"p6");
}

fn p9_a() {
    foo(x::<u8>, !!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"p9");
}

fn p12_a() {
    foo(self::x, !!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"p12");
}

fn plet_a() {
    let A::X = !!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"plet";
}

fn fcall_a() {
    (x.f)(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"fcall");
}

fn nestfn_a() {
    fn x() { baz(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"nestfn"); }
}

fn nc_targs_a() {
    let x: V<Ta0, Ta1, Ta2, Ta3, Ta4, Ta5, Ta6, Ta7, Ta8, Ta9, Ta10, Ta11, Ta12, Ta13, Ta14, Ta15, Ta16, Ta17, Ta18, Ta19, Ta20, Ta21, Ta22, Ta23, Ta24, Ta25, Ta26, Ta27, Ta28, Ta29, Ta30, Ta31, Ta32, Ta33, Ta34, Ta35, Ta36, Ta37, Ta38, Ta39, Ta40, Ta41, Ta42, Ta43, Ta44, Ta45, Ta46, Ta47, Ta48, Ta49, Ta50, Ta51, Ta52, Ta53, Ta54, Ta55, Ta56, Ta57, Ta58, Ta59> = 1;
}

#[derive(Da0, Da1, Da2, Da3, Da4, Da5, Da6, Da7, Da8, Da9, Da10, Da11, Da12, Da13, Da14, Da15, Da16, Da17, Da18, Da19, Da20, Da21, Da22, Da23, Da24, Da25, Da26, Da27, Da28, Da29, Da30, Da31, Da32, Da33, Da34, Da35, Da36, Da37, Da38, Da39, Da40, Da41, Da42, Da43, Da44, Da45, Da46, Da47, Da48, Da49, Da50, Da51, Da52, Da53, Da54, Da55, Da56, Da57, Da58, Da59)]
struct Aa1;
fn nc_reta() -> (Ra0, Ra1, Ra2, Ra3, Ra4, Ra5, Ra6, Ra7, Ra8, Ra9, Ra10, Ra11, Ra12, Ra13, Ra14, Ra15, Ra16, Ra17, Ra18, Ra19, Ra20, Ra21, Ra22, Ra23, Ra24, Ra25, Ra26, Ra27, Ra28, Ra29, Ra30, Ra31, Ra32, Ra33, Ra34, Ra35, Ra36, Ra37, Ra38, Ra39, Ra40, Ra41, Ra42, Ra43, Ra44, Ra45, Ra46, Ra47, Ra48, Ra49, Ra50, Ra51, Ra52, Ra53, Ra54, Ra55, Ra56, Ra57, Ra58, Ra59) {}
fn nc_cond_a() {
    if let Some(x) = baz(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"nc_cond") { p(1); }
}

extern "C" { fn ex0(); fn ex1(); fn ex2(); fn ex3(); fn ex4(); fn ex5(); fn ex6(); fn ex7(); fn ex8(); fn ex9(); fn ex10(); fn ex11(); }
fn nc_exta() {}
fn Qfnw26() { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!"W_fnw_26"); }
fn Qfnw29() { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"W_fnw_29"); }
fn Qfnw32() { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"W_fnw_32"); }
fn Qfnw35() { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"W_fnw_35"); }
impl Qimplw23 { fn a() { foo(!!!!!!!!!!!!!!!!!!!!!!!"W_implw_23"); } }
impl Qimplw26 { fn a() { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!"W_implw_26"); } }
impl Qimplw29 { fn a() { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"W_implw_29"); } }
impl Qimplw32 { fn a() { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"W_implw_32"); } }
mod Qmodw24 { fn a() { foo(!!!!!!!!!!!!!!!!!!!!!!!!"W_modw_24"); } }
mod Qmodw27 { fn a() { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!"W_modw_27"); } }
mod Qmodw30 { fn a() { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"W_modw_30"); } }
struct Qstructw25 { a: [u8; !!!!!!!!!!!!!!!!!!!!!!!!!"W_structw_25"] }
struct Qstructw28 { a: [u8; !!!!!!!!!!!!!!!!!!!!!!!!!!!!"W_structw_28"] }
struct Qstructw31 { a: [u8; !!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"W_structw_31"] }
struct Qstructw34 { a: [u8; !!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"W_structw_34"] }
pub(crate) fn Qpubw23() { foo(!!!!!!!!!!!!!!!!!!!!!!!"W_pubw_23"); }
pub(crate) fn Qpubw26() { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!"W_pubw_26"); }
pub(crate) fn Qpubw29() { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"W_pubw_29"); }
pub(crate) fn Qpubw32() { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"W_pubw_32"); }
fn Qwhr21<T>() where T: A { foo(!!!!!!!!!!!!!!!!!!!!!"W_whr_21"); }
fn Qwhr24<T>() where T: A { foo(!!!!!!!!!!!!!!!!!!!!!!!!"W_whr_24"); }
fn Qwhr27<T>() where T: A { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!"W_whr_27"); }
foo!(a && b || c >> d ..= e != f -> g => h :: i 'a 1.5 !!!!!!!!!"W_rawm_9");
foo!(a && b || c >> d ..= e != f -> g => h :: i 'a 1.5 !!!!!!!!!!!!"W_rawm_12");
foo!(a && b || c >> d ..= e != f -> g => h :: i 'a 1.5 !!!!!!!!!!!!!!!"W_rawm_15");
foo!(a && b || c >> d ..= e != f -> g => h :: i 'a 1.5 !!!!!!!!!!!!!!!!!!"W_rawm_18");
foo!(&&a !!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"W_rawamp_31");
foo!(&&a !!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"W_rawamp_34");
