//! @explain @see 実行時アセットの内容(共通ヘッダーの後ろ)を、リトルエンディアンで決定的に書く入れ物。名簿と台本の内容の書き手が持ち、値の書き方の土台を共有する。
//! 参照: `_doc/設計/アセット実行時形式.md`

use blitz_engine::バイト列の読み書きError;

/// @explain @contract 内容の書き手とは、実行時アセットの内容のバイト列を先頭から書き足していく入れ物のことである。件数・文字列・整数・有無の書き方だけを持ち、何のアセットの並べ方かは知らない。
pub(crate) struct 内容の書き手 {
    バイト列: Vec<u8>,
}

impl 内容の書き手 {
    pub(crate) fn new() -> Self {
        Self { バイト列: Vec::new() }
    }

    // @contract @explain 件数と文字列のバイト長は4バイトで書く。u32に収まらなければ断る。
    pub(crate) fn try_write件数(&mut self, 件数: usize) -> Result<(), バイト列の読み書きError> {
        self.try_write_u32(件数)
    }

    // @explain 4バイトの符号なし整数を書く。章や時間帯の番号のように、件数でない値にも使う。
    pub(crate) fn try_write_u32(&mut self, 値: usize) -> Result<(), バイト列の読み書きError> {
        let 値 = u32::try_from(値).map_err(|_| バイト列の読み書きError::件数表現不能)?;
        self.バイト列.extend_from_slice(&値.to_le_bytes());
        Ok(())
    }

    pub(crate) fn write_u64(&mut self, 値: u64) {
        self.バイト列.extend_from_slice(&値.to_le_bytes());
    }

    pub(crate) fn write_i32(&mut self, 値: i32) {
        self.バイト列.extend_from_slice(&値.to_le_bytes());
    }

    pub(crate) fn write_f32(&mut self, 値: f32) {
        self.バイト列.extend_from_slice(&値.to_le_bytes());
    }

    // @explain 有無は1バイトで書く。無いなら0、あるなら1である。
    pub(crate) fn write有無(&mut self, あるか: bool) {
        self.バイト列.push(u8::from(あるか));
    }

    pub(crate) fn try_write文字列(&mut self, 文字列: &str) -> Result<(), バイト列の読み書きError> {
        self.try_write件数(文字列.len())?;
        self.バイト列.extend_from_slice(文字列.as_bytes());
        Ok(())
    }

    pub(crate) fn intoバイト列(self) -> Vec<u8> {
        self.バイト列
    }
}
