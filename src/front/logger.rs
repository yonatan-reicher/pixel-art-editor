use std::{
    fs::{self, File},
    io::Write,
    path::Path,
};

pub fn init() {
    log::set_logger(&Logger).unwrap();
    log::set_max_level(log::LevelFilter::Trace);
    Logger::clear();
}

pub struct Logger;

impl Logger {
    fn path() -> &'static Path {
        Path::new("/tmp/pixel-log")
    }

    fn clear() {
        fs::write(Self::path(), []).unwrap();
    }
}

impl log::Log for Logger {
    fn enabled(&self, _metadata: &log::Metadata) -> bool {
        true
    }

    fn log(&self, record: &log::Record) {
        let Ok(mut f) = fs::OpenOptions::new().append(true).open(Self::path()) else {
            return;
        };
        let level = record.level();
        let arguments = record.args();
        let key_values = record.key_values();
        write!(f, "{level} ").unwrap();
        write!(f, "\x1b[1;4m").unwrap(); // underlined bold
        write!(f, "{arguments}").unwrap();
        write!(f, "\x1b[m").unwrap(); // underlined bold
        write!(f, " ").unwrap();
        write!(f, "\x1b[2m").unwrap(); // faint
        key_values.visit(&mut Visitor(&mut f)).unwrap();
        write!(f, "\x1b[m").unwrap(); // reset
        writeln!(f).unwrap();

        struct Visitor<'f>(&'f mut File);

        impl<'kvs, 'f> log::kv::VisitSource<'kvs> for Visitor<'f> {
            fn visit_pair(
                &mut self,
                key: log::kv::Key<'kvs>,
                value: log::kv::Value<'kvs>,
            ) -> Result<(), log::kv::Error> {
                let value = serde_json::to_string(&value).unwrap();
                write!(self.0, " {key}={value}")?;
                Ok(())
            }
        }
    }

    fn flush(&self) {
        todo!()
    }
}
