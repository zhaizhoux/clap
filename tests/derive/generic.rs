use clap::{Args, Parser};

#[test]
fn generic_struct_flatten() {
    #[derive(Args, PartialEq, Debug)]
    struct Inner {
        pub(crate) answer: isize,
    }

    #[derive(Parser, PartialEq, Debug)]
    struct Outer<T: Args> {
        #[command(flatten)]
        pub(crate) inner: T,
    }

    assert_eq!(
        Outer {
            inner: Inner { answer: 42 }
        },
        Outer::parse_from(["--answer", "42"])
    );
}

#[test]
fn generic_struct_flatten_w_where_clause() {
    #[derive(Args, PartialEq, Debug)]
    struct Inner {
        pub(crate) answer: isize,
    }

    #[derive(Parser, PartialEq, Debug)]
    struct Outer<T>
    where
        T: Args,
    {
        #[command(flatten)]
        pub(crate) inner: T,
    }

    assert_eq!(
        Outer {
            inner: Inner { answer: 42 }
        },
        Outer::parse_from(["--answer", "42"])
    );
}

#[test]
fn generic_enum() {
    #[derive(Args, PartialEq, Debug)]
    struct Inner {
        pub(crate) answer: isize,
    }

    #[derive(Parser, PartialEq, Debug)]
    enum GenericEnum<T: Args> {
        Start(T),
        Stop,
    }

    assert_eq!(
        GenericEnum::Start(Inner { answer: 42 }),
        GenericEnum::parse_from(["test", "start", "42"])
    );
}

#[test]
fn generic_enum_w_where_clause() {
    #[derive(Args, PartialEq, Debug)]
    struct Inner {
        pub(crate) answer: isize,
    }

    #[derive(Parser, PartialEq, Debug)]
    enum GenericEnum<T>
    where
        T: Args,
    {
        Start(T),
        Stop,
    }

    assert_eq!(
        GenericEnum::Start(Inner { answer: 42 }),
        GenericEnum::parse_from(["test", "start", "42"])
    );
}

#[test]
fn generic_w_fromstr_trait_bound() {
    use std::str::FromStr;

    #[derive(Parser, PartialEq, Debug)]
    struct Opt<T>
    where
        T: FromStr + Send + Sync + Clone + 'static,
        <T as FromStr>::Err: std::error::Error + Sync + Send + 'static,
    {
        answer: T,
    }

    assert_eq!(
        Opt::<isize> { answer: 42 },
        Opt::<isize>::parse_from(["--answer", "42"])
    );
}

#[test]
fn generic_wo_trait_bound() {
    use std::time::Duration;

    #[derive(Parser, PartialEq, Debug)]
    struct Opt<T> {
        answer: isize,
        #[arg(skip)]
        took: Option<T>,
    }

    assert_eq!(
        Opt::<Duration> {
            answer: 42,
            took: None
        },
        Opt::<Duration>::parse_from(["--answer", "42"])
    );
}

#[test]
fn generic_where_clause_w_trailing_comma() {
    use std::str::FromStr;

    #[derive(Parser, PartialEq, Debug)]
    struct Opt<T>
    where
        T: FromStr + Send + Sync + Clone + 'static,
        <T as FromStr>::Err: std::error::Error + Sync + Send + 'static,
    {
        pub(crate) answer: T,
    }

    assert_eq!(
        Opt::<isize> { answer: 42 },
        Opt::<isize>::parse_from(["--answer", "42"])
    );
}

#[test]
fn generic_default_value_t_distinct_types() {
    use std::ffi::OsString;
    use std::marker::PhantomData;

    trait Service {
        const PORT: u16;
        const PORTS: &'static [u16];
        const NAME: &'static str;
        const NAMES: &'static [&'static str];
    }

    struct Http;
    struct Ssh;

    impl Service for Http {
        const PORT: u16 = 80;
        const PORTS: &'static [u16] = &[80, 443];
        const NAME: &'static str = "http";
        const NAMES: &'static [&'static str] = &["http", "https"];
    }

    impl Service for Ssh {
        const PORT: u16 = 22;
        const PORTS: &'static [u16] = &[22, 2222];
        const NAME: &'static str = "ssh";
        const NAMES: &'static [&'static str] = &["ssh", "sftp"];
    }

    #[derive(Args)]
    struct Listen<S: Service> {
        #[arg(long, default_value_t = S::PORT)]
        port: u16,
        #[arg(long, default_values_t = S::PORTS.to_vec())]
        ports: Vec<u16>,
        #[arg(long, default_value_os_t = OsString::from(S::NAME))]
        name: OsString,
        #[arg(long, default_values_os_t = S::NAMES.iter().map(OsString::from).collect::<Vec<_>>())]
        names: Vec<OsString>,
        #[arg(skip)]
        service: PhantomData<S>,
    }

    #[derive(Parser)]
    struct HttpCli {
        #[command(flatten)]
        listen: Listen<Http>,
    }

    #[derive(Parser)]
    struct SshCli {
        #[command(flatten)]
        listen: Listen<Ssh>,
    }

    let http = HttpCli::parse_from(["http"]);
    let ssh = SshCli::parse_from(["ssh"]);

    assert_eq!(http.listen.port, 80);
    assert_eq!(ssh.listen.port, 22);
    assert_eq!(http.listen.ports, vec![80, 443]);
    assert_eq!(ssh.listen.ports, vec![22, 2222]);
    assert_eq!(http.listen.name, OsString::from("http"));
    assert_eq!(ssh.listen.name, OsString::from("ssh"));
    assert_eq!(
        http.listen.names,
        vec![OsString::from("http"), OsString::from("https")]
    );
    assert_eq!(
        ssh.listen.names,
        vec![OsString::from("ssh"), OsString::from("sftp")]
    );
}

#[test]
fn generic_default_value_t_const_and_non_static() {
    use std::marker::PhantomData;

    #[derive(Parser)]
    struct ConstPort<const PORT: u16> {
        #[arg(long, default_value_t = PORT)]
        port: u16,
    }

    assert_eq!(ConstPort::<80>::parse_from(["test"]).port, 80);
    assert_eq!(ConstPort::<22>::parse_from(["test"]).port, 22);

    // Non-'static type parameter must still compile without extra bounds.
    #[derive(Parser)]
    struct Borrowed<T> {
        #[arg(long, default_value_t = 42)]
        answer: i32,
        #[arg(skip)]
        _marker: PhantomData<T>,
    }

    let local = String::from("local");
    let parsed = Borrowed::<&str>::parse_from(["test"]);
    assert_eq!(parsed.answer, 42);
    assert_eq!(local, "local");
}

#[test]
fn generic_subcommand_default_value_t() {
    use std::marker::PhantomData;

    trait PortDefault {
        const PORT: u16;
    }

    struct Alpha;
    struct Beta;

    impl PortDefault for Alpha {
        const PORT: u16 = 8080;
    }

    impl PortDefault for Beta {
        const PORT: u16 = 9090;
    }

    #[derive(Parser)]
    enum Cmd<P: PortDefault> {
        Serve {
            #[arg(long, default_value_t = P::PORT)]
            port: u16,
            #[arg(skip)]
            _marker: PhantomData<P>,
        },
    }

    let Cmd::Serve { port: p1, .. } = Cmd::<Alpha>::parse_from(["test", "serve"]);
    let Cmd::Serve { port: p2, .. } = Cmd::<Beta>::parse_from(["test", "serve"]);
    assert_eq!(p1, 8080);
    assert_eq!(p2, 9090);
}

