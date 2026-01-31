use std::{io::{Stdout, Write}, time::Duration};

#[derive(
    Debug,
    Clone,
)]

pub struct Pet<W>
where
    W: Write,
{
    pub(super) parsed: bool,

    pub frames: Vec<String>,

    pub time: Duration,

    pub name: String,

    pub writer: W,
}

impl<W> Pet<W> 
where
    W: Write,
{
    pub fn new<S>(
        name: impl AsRef<str>,
        frames: impl IntoIterator<Item = S>,
        frame_time: Duration,
        writer: W,
    ) -> Self
    where
        S: AsRef<str>,
    {
        let frames = frames.into_iter()
            .map(|x| x.as_ref().to_string())
            .collect::<Vec<String>>();

        let name = name.as_ref()
            .to_string();

        Self {
            time: frame_time,
            parsed: false,
            writer,
            frames,
            name,
        }
    }
}

// Built-in pets

pub use dino::dino;

mod dino {
    const F1: &str = include_str!("../pets/dino/1.frm");
    const F2: &str = include_str!("../pets/dino/2.frm");
    const F3: &str = include_str!("../pets/dino/3.frm");

    use std::{
        time::Duration,
        io::Write,
    };

    use super::Pet;

    pub fn dino<W>(w: W) -> Pet<W>
    where
        W: Write,
    {
        let mut frames = Vec::new();

        frames.extend_from_slice(&[F1, F2]);

        (0..30).for_each(|_| {
            frames.push(F3);
        });

        frames.extend_from_slice(&[F2, F1]);

        Pet::new(
            "dino",
            frames,
            Duration::from_millis(
                100,
            ),
            w,
        )
    }
}
