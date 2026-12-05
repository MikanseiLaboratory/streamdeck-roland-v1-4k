//! Generate the TypeScript contracts consumed by the property inspector.

fn main() -> Result<(), Box<dyn std::error::Error>> {
    v14k_plugin::force_link();
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../pi/src/generated");
    std::fs::create_dir_all(&root)?;
    let dest = root.join("contracts.ts");
    streamdeck_plugin::export_typescript(&dest)?;
    let source = std::fs::read_to_string(&dest)?;
    let exported = source.replace("\ntype ", "\nexport type ");
    std::fs::write(&dest, exported)?;
    println!("wrote {}", dest.display());
    Ok(())
}
