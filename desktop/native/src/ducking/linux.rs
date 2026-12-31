use super::*;
use libpulse_binding::{
    callbacks::ListResult,
    context::{self, Context},
    def::BufferAttr,
    mainloop::standard::Mainloop,
    proplist::properties,
    sample::{Format, Spec},
    stream::{self, PeekResult, Stream},
};
use std::{cell::RefCell, collections::HashMap, rc::Rc};

type Inputs = HashMap<u32, (String, u32)>;
pub struct Backend {
    streams: HashMap<Option<u32>, Stream>,
    ctx: Context,
    mainloop: Mainloop,
    inputs: Rc<RefCell<Inputs>>,
    sinks: Rc<RefCell<HashMap<u32, String>>>,
    refresh: Instant,
}
impl Backend {
    pub fn new() -> Option<Self> {
        let mainloop = Mainloop::new()?;
        let mut ctx = Context::new(&mainloop, "mashiro")?;
        ctx.connect(None, context::FlagSet::NOAUTOSPAWN, None)
            .ok()?;
        Some(Self {
            streams: Default::default(),
            ctx,
            mainloop,
            inputs: Default::default(),
            sinks: Default::default(),
            refresh: Instant::now(),
        })
    }
    fn discover(&mut self) {
        let sinks = self.sinks.clone();
        self.ctx.introspect().get_sink_info_list(move |item| {
            if let ListResult::Item(sink) = item {
                if let Some(name) = &sink.monitor_source_name {
                    sinks.borrow_mut().insert(sink.index, name.to_string());
                }
            }
        });
        let inputs = self.inputs.clone();
        let mut next = Inputs::new();
        self.ctx
            .introspect()
            .get_sink_input_info_list(move |item| match item {
                ListResult::Item(input) => {
                    let props = &input.proplist;
                    if props
                        .get_str(properties::APPLICATION_PROCESS_ID)
                        .and_then(|s| s.parse::<u32>().ok())
                        == Some(std::process::id())
                    {
                        return;
                    }
                    if let Some(name) = props
                        .get_str(properties::APPLICATION_PROCESS_BINARY)
                        .or_else(|| props.get_str(properties::APPLICATION_NAME))
                    {
                        next.insert(input.index, (name, input.sink));
                    }
                }
                ListResult::End => *inputs.borrow_mut() = std::mem::take(&mut next),
                ListResult::Error => {}
            });
    }
    fn connect(&mut self, key: Option<u32>, source: Option<&str>) -> Option<Stream> {
        // Ask the server for peak levels only, not a full audio stream.
        let spec = Spec {
            format: Format::F32le,
            channels: 1,
            rate: 30,
        };
        let mut stream = Stream::new(&mut self.ctx, "mashiro peak", &spec, None)?;
        if let Some(index) = key {
            stream.set_monitor_stream(index).ok()?;
        }
        let attr = BufferAttr {
            maxlength: u32::MAX,
            fragsize: 4,
            ..Default::default()
        };
        stream
            .connect_record(
                source,
                Some(&attr),
                stream::FlagSet::PEAK_DETECT | stream::FlagSet::ADJUST_LATENCY,
            )
            .ok()?;
        Some(stream)
    }
    pub fn sample(&mut self, cfg: &Settings, out: &mut Status) -> bool {
        for _ in 0..16 {
            match self.mainloop.iterate(false) {
                libpulse_binding::mainloop::standard::IterateResult::Success(0) => break,
                libpulse_binding::mainloop::standard::IterateResult::Success(_) => {}
                _ => return false,
            }
        }
        if self.ctx.get_state() != context::State::Ready {
            return self.ctx.get_state().is_good();
        }
        if Instant::now() >= self.refresh {
            self.discover();
            self.refresh = Instant::now() + Duration::from_secs(1);
        }
        let mut wanted = HashMap::new();
        if cfg.microphone {
            wanted.insert(None, None);
        }
        for (&index, (name, sink)) in self.inputs.borrow().iter() {
            out.applications.push((name.clone(), 0.));
            if cfg.listens_to(name) {
                if let Some(source) = self.sinks.borrow().get(sink) {
                    wanted.insert(Some(index), Some(source.clone()));
                }
            }
        }
        self.streams
            .retain(|key, s| wanted.contains_key(key) && s.get_state().is_good());
        for (key, source) in wanted {
            if !self.streams.contains_key(&key) {
                if let Some(stream) = self.connect(key, source.as_deref()) {
                    self.streams.insert(key, stream);
                } else {
                    out.error = Some("Источник недоступен".into());
                    continue;
                }
            }
            let stream = self.streams.get_mut(&key).unwrap();
            if stream.get_state() != stream::State::Ready {
                continue;
            }
            let mut peak = 0f32;
            while stream.readable_size().unwrap_or(0) > 0 {
                match stream.peek() {
                    Ok(PeekResult::Data(bytes)) => {
                        for sample in bytes.chunks_exact(4) {
                            peak = peak.max(f32::from_le_bytes(sample.try_into().unwrap()).abs());
                        }
                    }
                    Ok(PeekResult::Hole(_)) => {}
                    _ => break,
                }
                if stream.discard().is_err() {
                    break;
                }
            }
            match key {
                None => out.microphone = peak,
                Some(index) => {
                    if let Some((name, _)) = self.inputs.borrow().get(&index) {
                        out.applications.push((name.clone(), peak));
                    }
                }
            }
        }
        true
    }
}
