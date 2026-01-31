use std::{io::{self, Write}, thread};

use crossterm::{
    terminal::{Clear, ClearType},
    cursor::MoveTo,
    style::Print,
};

use crate::{parser, pet::Pet};

fn clear(w: &mut impl Write) -> io::Result<()> {
    crossterm::queue!(
        w,
        Clear(ClearType::All),
        MoveTo(0,0),
    )
}

pub trait Animate {
    fn animate(&mut self) -> io::Result<()>;

    fn r#loop(&mut self) -> io::Result<()>;
}

impl<W> Animate for Pet<W>
where
    W: Write,
{
    #[inline]
    fn animate(&mut self) -> io::Result<()> {
        if !self.parsed {
            self.frames.iter_mut()
                .for_each(|x| {
                    *x = parser::parse(&x);
                });

            self.parsed = true;
        }

        self.frames.iter().try_for_each(|x| {
            clear(&mut self.writer)?;

            crossterm::queue!(
                self.writer,
                Print(x),
            )?;

            self.writer.flush()?;

            thread::sleep(
                self.time,
            );

            Ok(()) as io::Result<()>
        })?;

        Ok(())
    }

    #[inline]
    fn r#loop(&mut self) -> io::Result<()> {
        loop { self.animate()?; }
    }
}
