fn admit(
    budget: FactReadBudget,
    shown: usize,
    used: &mut usize,
    kind: &str,
    key: &str,
    measure: impl FnOnce() -> Result<usize, GuardError>,
) -> Result<Option<usize>, GuardError> {
    if shown >= budget.rows() {
        return Ok(None);
    }
    let width = measure()?;
    if width <= budget.decoded_bytes() - *used {
        *used += width;
        return Ok(Some(width));
    }
    if shown == 0 {
        return Err(GuardError::Invalid(format!(
            "{kind} {key:?} has {width} body bytes, exceeding this call's {}-byte decoded budget",
            budget.decoded_bytes(),
        )));
    }
    Ok(None)
}
