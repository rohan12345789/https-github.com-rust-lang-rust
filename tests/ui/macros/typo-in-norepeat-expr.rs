//@ run-rustfix
macro_rules! m {
    (begin $ard:ident end) => {
        [$arg] //~ ERROR: expected expression, found `$`
        //~^ HELP: this could be a typo, there is a macro argument with similar name
    };
}

fn main() {
    let x = 1;
    let _ = m![begin x end];
}
