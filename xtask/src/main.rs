use parcel_tasks::Parcel;

fn main() -> anyhow::Result<()> {
    let parcel = Parcel::build("gitstat", env!("CARGO_PKG_VERSION"))
        .cargo_binaries(&["gitstat"])
        .pkg_data(&["zshrc.sh"])?
        .finish();
    parcel_tasks::main(parcel);
}
