// Needs only: cargo add semanticant-value semanticant-pack
use semanticant_value::{NumberRules, parse_numbers};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    // demo_pack() (below) is a few number words; real language data loads with Pack::open.
    let rules = NumberRules::from_pack(&demo_pack()?, '.', &[','])?;
    for n in parse_numbers("one hundred and twenty-three apples", &rules) {
        println!("{}", n.value.value); // 123
    }
    Ok(())
}

// The repository's packs/ directory has full packs; this one is built in memory.
fn demo_pack() -> Result<semanticant_pack::Pack, Box<dyn std::error::Error>> {
    use semanticant_pack::{Pack, parse_manifest, sha256_hex};
    let words = "one\tunit\t1\ntwo\tunit\t2\nthree\tunit\t3\ntwenty\ttens\t20\nhundred\tscale\t100\nand\tconnector\n";
    let manifest = format!(
        "schema = 1\nname = 'demo'\nversion = '1'\nkind = 'number-words'\nlang = 'en'\n\
         [provenance]\nsource = 'this example'\nlicence = 'MIT OR Apache-2.0'\ncredit = 'semanticant contributors'\n\
         [[files]]\nname = 'words.tsv'\nsha256 = '{}'\n",
        sha256_hex(words.as_bytes())
    );
    let files = [("words.tsv".to_string(), words.as_bytes().to_vec())].into();
    Ok(Pack::from_parts(parse_manifest(&manifest)?, files)?)
}
