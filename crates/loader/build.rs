#[path = "winres.rs"] mod winres;

fn main() {
   winres::embed(
      winres::Kind::Dll,
      "moonlight.dll",
      "MoonLight runtime for Discord Phoenix",
      None,
   );
}
