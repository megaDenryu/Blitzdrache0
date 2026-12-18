//! @external @explain SHA-256の既知の入力との一致。空の入力・"abc"・2塊にまたがる長い入力の3つで、詰め物と長さの符号化と圧縮を固定する。

use crate::reports::xpbd並列方式の計測::sha256::calc十六進の指紋;

struct 既知の入力の見本 {
    名前: &'static str,
    入力: &'static [u8],
    期待する指紋: &'static str,
}

#[rustfmt::skip]
fn 既知の入力の見本一覧() -> [既知の入力の見本; 3] {
    [
        既知の入力の見本 { 名前: "空の入力", 入力: b"", 期待する指紋: "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855" },
        既知の入力の見本 { 名前: "abc", 入力: b"abc", 期待する指紋: "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad" },
        既知の入力の見本 { 名前: "二塊にまたがる入力", 入力: b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq", 期待する指紋: "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1" },
    ]
}

#[test]
fn 既知の入力の指紋は既知の値である() {
    let 失敗一覧: Vec<String> = 既知の入力の見本一覧()
        .iter()
        .filter_map(|見本| {
            let 実際 = calc十六進の指紋(見本.入力);
            (実際 != 見本.期待する指紋).then(|| format!("見本「{}」: 指紋が{実際}で、期待は{}である", 見本.名前, 見本.期待する指紋))
        })
        .collect();
    assert!(失敗一覧.is_empty(), "{}", 失敗一覧.join("\n"));
}
