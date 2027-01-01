fn w_if_32_a() {
    if x { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"w_if_32"); }
}

fn w_if_34_a() {
    if x { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"w_if_34"); }
}

fn w_if_36_a() {
    if x { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"w_if_36"); }
}

fn w_if_38_a() {
    if x { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"w_if_38"); }
}

fn w_ifelse_27_a() {
    if x { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!"w_ifelse_27"); } else { y }
}

fn w_ifelse_29_a() {
    if x { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"w_ifelse_29"); } else { y }
}

fn w_ifelse_31_a() {
    if x { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"w_ifelse_31"); } else { y }
}

fn w_ifelse_33_a() {
    if x { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"w_ifelse_33"); } else { y }
}

fn w_ifelse_35_a() {
    if x { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"w_ifelse_35"); } else { y }
}

fn w_unsafe_33_a() {
    unsafe { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"w_unsafe_33"); }
}

fn w_unsafe_35_a() {
    unsafe { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"w_unsafe_35"); }
}

fn w_unsafe_37_a() {
    unsafe { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"w_unsafe_37"); }
}

fn w_unsafe_39_a() {
    unsafe { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"w_unsafe_39"); }
}

fn w_blk_33_a() {
    { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"w_blk_33"); }
}

fn w_blk_35_a() {
    { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"w_blk_35"); }
}

fn w_blk_37_a() {
    { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"w_blk_37"); }
}

fn w_blk_39_a() {
    { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"w_blk_39"); }
}

fn w_blk_41_a() {
    { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"w_blk_41"); }
}

fn w_match_32_a() {
    match x { y => foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"w_match_32"), }
}

fn w_match_34_a() {
    match x { y => foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"w_match_34"), }
}

fn w_match_36_a() {
    match x { y => foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"w_match_36"), }
}

fn w_match_38_a() {
    match x { y => foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"w_match_38"), }
}

fn w_letblk_29_a() {
    let z = { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"w_letblk_29"); };
}

fn w_letblk_31_a() {
    let z = { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"w_letblk_31"); };
}

fn w_letblk_33_a() {
    let z = { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"w_letblk_33"); };
}

fn w_letblk_35_a() {
    let z = { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"w_letblk_35"); };
}

fn w_letblk_37_a() {
    let z = { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"w_letblk_37"); };
}

fn w_closure_30_a() {
    let z = |x| foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"w_closure_30");
}

fn w_closure_32_a() {
    let z = |x| foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"w_closure_32");
}

fn w_closure_34_a() {
    let z = |x| foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"w_closure_34");
}

fn w_closure_36_a() {
    let z = |x| foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"w_closure_36");
}

fn w_loopstmt_32_a() {
    loop { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"w_loopstmt_32"); } bar();
}

fn w_loopstmt_34_a() {
    loop { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"w_loopstmt_34"); } bar();
}

fn w_loopstmt_36_a() {
    loop { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"w_loopstmt_36"); } bar();
}

fn w_loopstmt_38_a() {
    loop { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"w_loopstmt_38"); } bar();
}

fn w_loopstmt_40_a() {
    loop { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"w_loopstmt_40"); } bar();
}

fn w_ifstmt_32_a() {
    if x { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"w_ifstmt_32"); } bar();
}

fn w_ifstmt_34_a() {
    if x { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"w_ifstmt_34"); } bar();
}

fn w_ifstmt_36_a() {
    if x { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"w_ifstmt_36"); } bar();
}

fn w_ifstmt_38_a() {
    if x { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"w_ifstmt_38"); } bar();
}

