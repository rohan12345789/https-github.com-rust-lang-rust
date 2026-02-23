macro_rules! err {
    (begin $follow:ident end $arg:expr) => {
        [$arg]
    };
    (begin1 $arg1:ident end $agr2:expr) => {
        [$follow] //~ ERROR: expected expression, found `$`
        //~^ NOTE: there is an exact macro argument in the other matcher
        //~| NOTE: expected expression
    };
}

macro_rules! err1 {
    (begin $follow:ident end $arg:expr) => {
        [$arg]
    };
    (begin1 $arg1:ident end) => {
        [$follo] //~ ERROR: expected expression, found `$`
        //~| NOTE: expected expression
        //~| HELP: this could be a typo, there is a macro argument with similar name in the other matcher
    };
}

macro_rules! err2 {
    (begin $follow:ident end $arg:expr) => {
        [$arg]
    };
    (begin1 $arg1:ident end) => {
        [$xyz] //~ ERROR: expected expression, found `$`
        //~^ NOTE: expected expression
        //~| NOTE: this could be a typo, there is no macro argument with similar name, available macro arguments are: $arg1
    };
}

fn main () {
    let _ = err![begin1 x  end ig]; //~ NOTE: in this expansion of err!
    let _ = err1![begin1 x  end]; //~ NOTE: in this expansion of err1!
            //~| NOTE: in this expansion of err1!
    let _ = err2![begin1 x  end]; //~ NOTE: in this expansion of err2!
}
