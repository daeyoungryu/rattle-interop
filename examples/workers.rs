use rattle_interop::client::Client;

fn main() -> std::io::Result<()> {
    let dir = std::env::args_os()
        .nth(1)
        .expect("Pass the absolute worker directory");
    let w = Client::new(dir)?;
    assert_eq!(w.dtw(&[0], &[1, 2])?, 3);
    assert_eq!(
        w.edit(&[("서울", "서울시"), ("kitten", "sitting")])?,
        [1, 3]
    );
    assert_eq!(w.luhn(&["123455", "123456"])?, [true, false]);
    assert_eq!(w.tile_ids(&[[1, 1, 1]])?, [3]);
    println!("Local worker calls passed");
    Ok(())
}
