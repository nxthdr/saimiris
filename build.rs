extern crate capnpc;

fn main() {
    capnpc::CompilerCommand::new()
        .src_prefix("schemas")
        .file("schemas/probe.capnp")
        .run()
        .expect("capnp compiles");

    capnpc::CompilerCommand::new()
        .src_prefix("schemas")
        .file("schemas/reply.capnp")
        .run()
        .expect("capnp compiles");
}
