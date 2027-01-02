//! Turns the checked-in descriptor set into messages and service traits.
//! `npm run gen` in webui/ writes it from proto/, so building this crate needs
//! neither buf nor protoc. CI checks that it is up to date.

fn main() {
    println!("cargo:rerun-if-changed=katalab.binpb");
    connectrpc_build::Config::new()
        .files(&[
            "katalab/runner/v1/runner.proto",
            "katalab/v1/account.proto",
            "katalab/v1/course.proto",
            "katalab/v1/live.proto",
            "katalab/v1/mail.proto",
            "katalab/v1/notification.proto",
            "katalab/v1/practice.proto",
            "katalab/v1/report.proto",
            "katalab/v1/run.proto",
            "katalab/v1/site.proto",
            "katalab/v1/tutor.proto",
        ])
        .descriptor_set("katalab.binpb")
        .include_file("_connectrpc.rs")
        .compile()
        .expect("generate code from katalab.binpb");
    name_the_trait();
}

/// `AccountService` has a call `Register`, and the generated `AccountServiceExt` has a
/// method `register` for every service, so `svc.register(…)` means two things. It says
/// here which trait is meant, until connectrpc-codegen does so itself.
fn name_the_trait() {
    let out = std::env::var("OUT_DIR").expect("OUT_DIR");
    let file = std::path::Path::new(&out).join("katalab.v1.account.__connect.rs");
    let code = std::fs::read_to_string(&file).expect("read the generated calls");
    let clear = code.replace("svc.register(ctx", "AccountService::register(&*svc, ctx");
    assert_ne!(code, clear, "the generated code looks different now");
    std::fs::write(&file, clear).expect("write the generated calls");
}
