fn w_if_32_b() {
    if x { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"w_if_32"); }
}

fn w_if_34_b() {
    if x { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"w_if_34"); }
}

fn w_if_36_b() {
    if x { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"w_if_36"); }
}

fn w_if_38_b() {
    if x { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"w_if_38"); }
}

fn w_ifelse_27_b() {
    if x { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!"w_ifelse_27"); } else { y }
}

fn w_ifelse_29_b() {
    if x { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"w_ifelse_29"); } else { y }
}

fn w_ifelse_31_b() {
    if x { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"w_ifelse_31"); } else { y }
}

fn w_ifelse_33_b() {
    if x { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"w_ifelse_33"); } else { y }
}

fn w_ifelse_35_b() {
    if x { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"w_ifelse_35"); } else { y }
}

fn w_unsafe_33_b() {
    unsafe { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"w_unsafe_33"); }
}

fn w_unsafe_35_b() {
    unsafe { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"w_unsafe_35"); }
}

fn w_unsafe_37_b() {
    unsafe { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"w_unsafe_37"); }
}

fn w_unsafe_39_b() {
    unsafe { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"w_unsafe_39"); }
}

fn w_blk_33_b() {
    { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"w_blk_33"); }
}

fn w_blk_35_b() {
    { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"w_blk_35"); }
}

fn w_blk_37_b() {
    { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"w_blk_37"); }
}

fn w_blk_39_b() {
    { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"w_blk_39"); }
}

fn w_blk_41_b() {
    { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"w_blk_41"); }
}

fn w_match_32_b() {
    match x { y => foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"w_match_32"), }
}

fn w_match_34_b() {
    match x { y => foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"w_match_34"), }
}

fn w_match_36_b() {
    match x { y => foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"w_match_36"), }
}

fn w_match_38_b() {
    match x { y => foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"w_match_38"), }
}

fn w_letblk_29_b() {
    let z = { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"w_letblk_29"); };
}

fn w_letblk_31_b() {
    let z = { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"w_letblk_31"); };
}

fn w_letblk_33_b() {
    let z = { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"w_letblk_33"); };
}

fn w_letblk_35_b() {
    let z = { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"w_letblk_35"); };
}

fn w_letblk_37_b() {
    let z = { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"w_letblk_37"); };
}

fn w_closure_30_b() {
    let z = |x| foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"w_closure_30");
}

fn w_closure_32_b() {
    let z = |x| foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"w_closure_32");
}

fn w_closure_34_b() {
    let z = |x| foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"w_closure_34");
}

fn w_closure_36_b() {
    let z = |x| foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"w_closure_36");
}

fn w_loopstmt_32_b() {
    loop { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"w_loopstmt_32"); } bar();
}

fn w_loopstmt_34_b() {
    loop { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"w_loopstmt_34"); } bar();
}

fn w_loopstmt_36_b() {
    loop { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"w_loopstmt_36"); } bar();
}

fn w_loopstmt_38_b() {
    loop { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"w_loopstmt_38"); } bar();
}

fn w_loopstmt_40_b() {
    loop { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"w_loopstmt_40"); } bar();
}

fn w_ifstmt_32_b() {
    if x { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"w_ifstmt_32"); } bar();
}

fn w_ifstmt_34_b() {
    if x { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"w_ifstmt_34"); } bar();
}

fn w_ifstmt_36_b() {
    if x { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"w_ifstmt_36"); } bar();
}

fn w_ifstmt_38_b() {
    if x { foo(!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"w_ifstmt_38"); } bar();
}

