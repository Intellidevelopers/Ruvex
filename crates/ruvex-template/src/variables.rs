use super::*;
pub fn active(var: &Variable, values: &BTreeMap<String, Value>) -> bool {
    var.when
        .as_ref()
        .is_none_or(|c| values.get(&c.variable) == Some(&c.equals))
}
pub fn parse_input(var: &Variable, raw: &str) -> Result<Value> {
    let value = match var.kind {
        Kind::Number | Kind::Boolean | Kind::Confirmation | Kind::Multiselect => {
            serde_json::from_str(raw)
                .with_context(|| format!("{} requires a JSON number, boolean or array", var.name))?
        }
        _ => Value::String(raw.to_owned()),
    };
    validate_value(var, &value)?;
    Ok(value)
}
pub fn validate_value(var: &Variable, value: &Value) -> Result<()> {
    let valid = match var.kind {
        Kind::Number => value.as_f64().is_some_and(|n| {
            n.is_finite() && var.min.is_none_or(|m| n >= m) && var.max.is_none_or(|m| n <= m)
        }),
        Kind::Boolean | Kind::Confirmation => value.is_boolean(),
        Kind::Multiselect => value.as_array().is_some_and(|a| {
            (!var.required || !a.is_empty())
                && a.iter().all(|v| {
                    v.as_str()
                        .is_some_and(|s| var.choices.iter().any(|c| c == s))
                })
        }),
        _ => value.as_str().is_some_and(|s| {
            if s.len() > 8192 || s.contains('\0') || (var.required && s.trim().is_empty()) {
                return false;
            }
            match var.kind {
                Kind::Select => var.choices.iter().any(|c| c == s),
                Kind::Path => ruvex_core::paths::safe_relative(s).is_ok(),
                Kind::Email => s.split_once('@').is_some_and(|(a, b)| {
                    !a.is_empty() && b.contains('.') && !s.chars().any(char::is_whitespace)
                }),
                Kind::Url => url::Url::parse(s).is_ok_and(|u| {
                    matches!(u.scheme(), "http" | "https")
                        && u.host_str().is_some()
                        && u.password().is_none()
                        && u.username().is_empty()
                }),
                _ => true,
            }
        }),
    };
    if !valid {
        bail!(
            "invalid value for {} ({:?}); check its type, choices and constraints",
            var.name,
            var.kind
        );
    }
    if let (Some(pattern), Some(text)) = (&var.pattern, value.as_str()) {
        if !regex::Regex::new(pattern)?.is_match(text) {
            bail!("{} does not match its validation pattern", var.name);
        }
    }
    Ok(())
}
pub fn resolve(
    manifest: &Manifest,
    name: &str,
    supplied: &BTreeMap<String, Value>,
) -> Result<BTreeMap<String, Value>> {
    ruvex_core::paths::slug(name)?;
    for key in supplied.keys() {
        if !manifest.variables.iter().any(|v| &v.name == key) {
            bail!("unknown variable: {key}");
        }
    }
    let mut values = BTreeMap::from([("project_name".into(), Value::String(name.into()))]);
    for var in &manifest.variables {
        if !active(var, &values) {
            if supplied.contains_key(&var.name) {
                bail!("{} is inactive for the selected options", var.name);
            }
            continue;
        }
        if let Some(value) = supplied.get(&var.name).or(var.default.as_ref()) {
            validate_value(var, value)?;
            values.insert(var.name.clone(), value.clone());
        } else if var.required {
            bail!(
                "missing required variable {}; pass --var {}=VALUE",
                var.name,
                var.name
            );
        }
    }
    Ok(values)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn strict_and_secret_safe() {
        let var = Variable {
            name: "token".into(),
            kind: Kind::Number,
            description: String::new(),
            default: None,
            required: true,
            choices: vec![],
            pattern: None,
            min: Some(1.0),
            max: Some(5.0),
            when: None,
        };
        let error = validate_value(&var, &Value::String("SECRET".into()))
            .unwrap_err()
            .to_string();
        assert!(!error.contains("SECRET"));
        assert!(validate_value(&var, &serde_json::json!(3)).is_ok());
        assert!(validate_value(&var, &serde_json::json!(6)).is_err());
    }
    #[test]
    fn strict_rendering() {
        assert!(render("{{ missing }}", &BTreeMap::new()).is_err());
    }
}
