//! Decode the wire format directly into the facade types.
//!
//! String fields are read as bytes and converted with
//! [`String::from_utf8_lossy`]: SLS stores values verbatim and may truncate a
//! long value (for example at 200 KiB) in the middle of a multi-byte UTF-8
//! character. A strict decoder rejects the whole response, so a consumer
//! retrying the same cursor never makes progress; here the invalid tail of
//! that one value becomes U+FFFD and every other field is unaffected.
//!
//! Keep field numbers in sync with logs.proto; tests compare the result with
//! the generated (strict) decoder, which remains the wire-format reference.
use crate::error::{DecodeError, Result};
use crate::{Log, LogContent, LogGroup, LogGroupList, LogTag};
use quick_protobuf::BytesReader;

impl LogGroupList {
    pub(crate) fn decode_lossy(bytes: &[u8]) -> Result<Self> {
        let mut r = BytesReader::from_bytes(bytes);
        let mut list = LogGroupList::default();
        while !r.is_eof() {
            match r.next_tag(bytes).map_err(err)? {
                10 => list
                    .log_groups
                    .push(nested(&mut r, bytes, read_log_group).map_err(err)?),
                tag => r.read_unknown(bytes, tag).map_err(err)?,
            }
        }
        Ok(list)
    }
}

/// A length-delimited nested message, decoded from its own sub-slice.
fn nested<M>(
    r: &mut BytesReader,
    bytes: &[u8],
    read: fn(&mut BytesReader, &[u8]) -> quick_protobuf::Result<M>,
) -> quick_protobuf::Result<M> {
    let sub = r.read_bytes(bytes)?;
    read(&mut BytesReader::from_bytes(sub), sub)
}

fn err(error: quick_protobuf::Error) -> crate::Error {
    crate::Error::Decode(DecodeError::from(error))
}

fn lossy_string(r: &mut BytesReader, bytes: &[u8]) -> quick_protobuf::Result<String> {
    r.read_bytes(bytes)
        .map(|value| String::from_utf8_lossy(value).into_owned())
}

fn read_log_group(r: &mut BytesReader, bytes: &[u8]) -> quick_protobuf::Result<LogGroup> {
    let mut group = LogGroup::default();
    while !r.is_eof() {
        match r.next_tag(bytes)? {
            10 => group.logs.push(nested(r, bytes, read_log)?),
            26 => group.topic = Some(lossy_string(r, bytes)?),
            34 => group.source = Some(lossy_string(r, bytes)?),
            50 => group.log_tags.push(nested(r, bytes, read_log_tag)?),
            tag => r.read_unknown(bytes, tag)?,
        }
    }
    Ok(group)
}

fn read_log(r: &mut BytesReader, bytes: &[u8]) -> quick_protobuf::Result<Log> {
    let mut log = Log::default();
    while !r.is_eof() {
        match r.next_tag(bytes)? {
            8 => log.time = r.read_uint32(bytes)?,
            18 => log
                .contents
                .push(nested(r, bytes, read_log_content)?),
            37 => log.time_ns = Some(r.read_fixed32(bytes)?),
            tag => r.read_unknown(bytes, tag)?,
        }
    }
    Ok(log)
}

fn read_log_content(r: &mut BytesReader, bytes: &[u8]) -> quick_protobuf::Result<LogContent> {
    let mut content = LogContent::default();
    while !r.is_eof() {
        match r.next_tag(bytes)? {
            10 => content.key = lossy_string(r, bytes)?,
            18 => content.value = lossy_string(r, bytes)?,
            tag => r.read_unknown(bytes, tag)?,
        }
    }
    Ok(content)
}

fn read_log_tag(r: &mut BytesReader, bytes: &[u8]) -> quick_protobuf::Result<LogTag> {
    let mut tag = LogTag::default();
    while !r.is_eof() {
        match r.next_tag(bytes)? {
            10 => tag.key = lossy_string(r, bytes)?,
            18 => tag.value = lossy_string(r, bytes)?,
            t => r.read_unknown(bytes, t)?,
        }
    }
    Ok(tag)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::internal;
    use quick_protobuf::{MessageRead, MessageWrite, Writer};

    /// The generated, strict decoder: the reference for valid input.
    fn generated_decoding(bytes: &[u8]) -> quick_protobuf::Result<LogGroupList> {
        let mut r = BytesReader::from_bytes(bytes);
        Ok(internal::LogGroupList::from_reader(&mut r, bytes)?.into())
    }

    fn list_bytes(groups: &[LogGroup]) -> Vec<u8> {
        let mut out = Vec::new();
        let mut w = Writer::new(&mut out);
        for group in groups {
            w.write_with_tag(10, |w| w.write_message(group)).unwrap();
        }
        out
    }

    fn sample_groups() -> Vec<LogGroup> {
        let mut first = LogGroup::new();
        first.set_topic("主题").set_source("");
        first.add_log_tag_kv("__pack_id__", "0123-4567").add_log_tag_kv("", "");
        for (time, ns, len) in [(0, None, 0), (u32::MAX, Some(999_999_999), 16384)] {
            let mut log = Log::from_unixtime(time);
            log.add_content_kv("字段", "值".repeat(len)).add_content_kv("", "");
            if let Some(ns) = ns {
                log.set_time_ns(ns);
            }
            first.add_log(log);
        }
        vec![first, LogGroup::new(), {
            let mut group = LogGroup::new();
            group.add_log(Log::new());
            group
        }]
    }

    #[test]
    fn matches_the_generated_decoder_on_valid_input() {
        let bytes = list_bytes(&sample_groups());
        let lossy = LogGroupList::decode_lossy(&bytes).unwrap();
        assert_eq!(lossy, generated_decoding(&bytes).unwrap());
        assert_eq!(lossy.log_groups, sample_groups());
        assert_eq!(
            LogGroupList::decode_lossy(&[]).unwrap(),
            LogGroupList::default()
        );
    }

    #[test]
    fn a_value_truncated_inside_a_character_decodes_lossily() {
        // 若返回 cut after the first byte of the next three-byte character,
        // as SLS truncates long values by bytes.
        let mut truncated = "结果；若返".as_bytes().to_vec();
        truncated.push(0xe5);
        let mut content = Vec::new();
        let mut w = Writer::new(&mut content);
        w.write_with_tag(10, |w| w.write_bytes(b"request_body")).unwrap();
        w.write_with_tag(18, |w| w.write_bytes(&truncated)).unwrap();
        let mut log = Vec::new();
        let mut w = Writer::new(&mut log);
        w.write_with_tag(8, |w| w.write_uint32(1)).unwrap();
        w.write_with_tag(18, |w| w.write_bytes(&content)).unwrap();
        let mut ok = Log::from_unixtime(2);
        ok.add_content_kv("k", "v");
        let mut group = Vec::new();
        let mut w = Writer::new(&mut group);
        w.write_with_tag(10, |w| w.write_bytes(&log)).unwrap();
        w.write_with_tag(10, |w| w.write_message(&ok)).unwrap();
        let mut list = Vec::new();
        Writer::new(&mut list)
            .write_with_tag(10, |w| w.write_bytes(&group))
            .unwrap();

        assert!(generated_decoding(&list).is_err(), "strict decoding rejects it");
        let decoded = LogGroupList::decode_lossy(&list).unwrap();
        let logs = decoded.log_groups[0].logs();
        assert_eq!(logs[0].contents()[0].key(), "request_body");
        assert_eq!(logs[0].contents()[0].value(), "结果；若返\u{fffd}");
        assert_eq!(logs[1], ok);
    }

    #[test]
    fn malformed_wire_data_is_still_an_error() {
        let mut bytes = list_bytes(&sample_groups());
        bytes.truncate(bytes.len() - 1);
        assert!(LogGroupList::decode_lossy(&bytes).is_err());
        assert!(LogGroupList::decode_lossy(&[0x0a, 0x05, 0x0a]).is_err());
    }

    #[test]
    fn group_size_matches_encoding() {
        for group in sample_groups() {
            assert_eq!(group.encode().unwrap().len(), group.get_size());
        }
    }
}
