/// Resolve a URL path relative to a page whose path is rooted at the repository.
/// The result is always a forward-slash-separated repository path.
pub(super) fn resolve(page: &str, target: &str) -> Option<String> {
    let target = decode(target)?;
    if target.is_empty() {
        return Some(page.to_owned());
    }
    if target.starts_with('/') || target.contains(['\\', ':', '?', '#']) || target.chars().any(char::is_control) {
        return None;
    }
    let (dir, _) = page.rsplit_once('/')?;
    let mut components: Vec<&str> = dir.split('/').collect();
    for component in target.split('/') {
        match component {
            "." | "" => (),
            ".." => {
                components.pop()?;
            }
            name => components.push(name),
        }
    }
    (!components.is_empty()).then(|| components.join("/"))
}

pub(super) fn decode(text: &str) -> Option<String> {
    let mut input = text.bytes();
    let mut bytes = Vec::with_capacity(text.len());
    while let Some(byte) = input.next() {
        bytes.push(if byte == b'%' {
            let hi = char::from(input.next()?).to_digit(16)?;
            let lo = char::from(input.next()?).to_digit(16)?;
            (hi * 16 + lo) as u8
        } else {
            byte
        });
    }
    String::from_utf8(bytes).ok()
}
