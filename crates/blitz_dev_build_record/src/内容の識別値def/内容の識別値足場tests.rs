#![allow(clippy::unwrap_used)]

use std::io::Read;

use super::内容の識別値;

// 1回の読み取りで少ししか返さない読み手。区切りをまたぐ読み方でも同じ値になるかを見る。
struct 少しずつ返す読み手<'a>(&'a [u8]);

impl Read for 少しずつ返す読み手<'_> {
    fn read(&mut self, 受け皿: &mut [u8]) -> std::io::Result<usize> {
        let 返す数 = self.0.len().min(受け皿.len()).min(3);
        受け皿[..返す数].copy_from_slice(&self.0[..返す数]);
        self.0 = &self.0[返す数..];
        Ok(返す数)
    }
}

fn 識別値(バイト列: &[u8]) -> 内容の識別値 {
    内容の識別値::try_from読み手(バイト列).unwrap()
}

#[test]
fn 公開されているfnv1aの値と一致する() {
    assert_eq!(識別値(b"").to_string(), "0:cbf29ce484222325");
    assert_eq!(識別値(b"a").to_string(), "1:af63dc4c8601ec8c");
    assert_eq!(識別値(b"foobar").to_string(), "6:85944171f73967e8");
}

#[test]
fn 読み手が少しずつ返しても同じ値になる() {
    let 内容 = b"0123456789abcdefghij";
    assert_eq!(内容の識別値::try_from読み手(少しずつ返す読み手(内容)).unwrap(), 識別値(内容));
}

#[test]
fn 表記を往復でき_壊れた表記を断る() {
    let 値 = 識別値(b"abc");
    assert_eq!(内容の識別値::parse表記(&値.to_string()), Some(値));
    for 壊れた表記 in ["", "1", "1:abc", ":cbf29ce484222325", "+1:cbf29ce484222325", "1:+bf29ce484222325", "1:cbf29ce48422232g"] {
        assert_eq!(内容の識別値::parse表記(壊れた表記), None, "{壊れた表記}");
    }
}
