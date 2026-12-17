use super::{lab, pairs, setting};
use crate::camera::Pose;
use crate::scene::{
    Hue, LIMIT, Params, Replay, Scene, View, parse_chart, parse_laws, parse_total, parse_weights,
};

/// Replay one built-in Stream address to its sample boundary. Frame pacing
/// does not affect the result. Never read local text or open an event URL.
pub fn stream(fragment: &str, scene: &mut Scene) -> Result<(), String> {
    let mut listed = Vec::new();
    for pair in pairs(fragment) {
        let (id, value) = pair?;
        match id {
            "view" | "feed" | "stop" | "laws" | "learn" | "error" | "shape" | "hue" | "weights"
            | "total" | "pose" | "rate" | "run" | "lag" | "wrap" => listed.push((id, value)),
            _ => return Err(format!("unsupported Stream control: {id}")),
        }
    }
    let get = |id: &str| setting(&listed, id);
    let (key, stop) = replay_range(&get)?;
    let mut params = stream_params(&get)?;
    stream_style(&get, &mut params)?;
    let replay = Replay::open(key).ok_or_else(|| format!("feed unavailable: {key}"))?;
    replay.configure(&mut params.stream);
    scene.forget_stream();
    scene.build(&params).map_err(|e| e.to_string())?;
    scene.feed(replay.end(stop), |words| replay.next(words));
    let mut footer = replay.credit();
    footer.push('\n');
    scene.forecast(&mut footer);
    scene.summary.push('\n');
    scene.summary.push_str(&footer);
    Ok(())
}

fn replay_range<'a>(get: &impl Fn(&str) -> Option<&'a str>) -> Result<(&'a str, usize), String> {
    if get("view") != Some("stream") {
        return Err("expected view=stream".into());
    }
    if get("pose").is_some_and(|s| Pose::parse(s).is_none()) {
        return Err("invalid pose".into());
    }
    if get("run").is_some_and(|s| s != "1") {
        return Err("use stop to replay a prefix, not a paused address".into());
    }
    if let Some(rate) = get("rate")
        && !rate.parse::<u8>().is_ok_and(|r| r <= 14)
    {
        return Err("expected rate from 0 to 14".into());
    }
    let key = get("feed").unwrap_or("demo");
    let stop = match get("stop") {
        Some(s) => super::stop(s),
        None if key != "demo" => Some(LIMIT),
        _ => None,
    }
    .ok_or_else(|| format!("expected stop from 0 to {LIMIT}"))?;
    Ok((key, stop))
}

fn stream_params<'a>(get: &impl Fn(&str) -> Option<&'a str>) -> Result<Params, String> {
    let (mut params, _, _) = lab("#")?;
    params.view = View::Stream;
    if let Some(weights) = get("weights") {
        params.weights = parse_weights(weights).map_err(|e| e.to_string())?;
    }
    if let Some(total) = get("total") {
        params.total = parse_total(total).ok_or("invalid total")?;
    }
    let settings = &mut params.stream;
    if let Some(laws) = get("laws") {
        settings.laws = parse_laws(laws);
    }
    if let Some(error) = get("error") {
        settings.error = error.parse().map_err(|_| "invalid error allowance")?;
    }
    if let Some(learn) = get("learn") {
        settings.learn = match learn {
            "0" => false,
            "1" => true,
            _ => return Err("expected learn=0 or 1".into()),
        };
    }
    Ok(params)
}

fn stream_style<'a>(
    get: &impl Fn(&str) -> Option<&'a str>,
    params: &mut Params,
) -> Result<(), String> {
    let settings = &mut params.stream;
    let lag = get("lag")
        .unwrap_or("6")
        .parse()
        .map_err(|_| "invalid lag")?;
    let wrap = get("wrap")
        .unwrap_or("100")
        .parse()
        .map_err(|_| "invalid wrap")?;
    if let Some(shape) = parse_chart(get("shape").unwrap_or("auto")).ok_or("invalid shape")? {
        settings.shape = Some(shape.tuned(lag, wrap).ok_or("invalid wave lag or wrap")?);
    }
    if let Some(hue) = get("hue") {
        settings.hue = Hue::parse(hue).ok_or("invalid hue")?;
    }
    Ok(())
}
