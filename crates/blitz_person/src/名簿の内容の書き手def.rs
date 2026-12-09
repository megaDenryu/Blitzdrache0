//! 名簿の内容(共通ヘッダーの後ろ)を、リトルエンディアンで決定的に書く入れ物。
//! 参照: `_doc/設計/アセット実行時形式.md`「人物の名簿内容の版1」

use blitz_engine::バイト列の読み書きError;
use blitz_math::メートル;

use crate::置いた人物;

/// 名簿の内容の書き手とは、名簿の内容のバイト列を先頭から書き足していく入れ物のことである。
pub(crate) struct 名簿の内容の書き手 {
    バイト列: Vec<u8>,
}

impl 名簿の内容の書き手 {
    pub(crate) fn new() -> Self {
        Self { バイト列: Vec::new() }
    }

    // 件数と文字列のバイト長は4バイトで書く。u32に収まらなければ断る。
    pub(crate) fn try_write件数(&mut self, 件数: usize) -> Result<(), バイト列の読み書きError> {
        self.try_writeu32(件数)
    }

    // 4バイトの符号なし整数を書く。章や時間帯の番号のように、件数でない値にも使う。
    pub(crate) fn try_writeu32(&mut self, 値: usize) -> Result<(), バイト列の読み書きError> {
        let 値 = u32::try_from(値).map_err(|_| バイト列の読み書きError::件数表現不能)?;
        self.バイト列.extend_from_slice(&値.to_le_bytes());
        Ok(())
    }

    pub(crate) fn writeu64(&mut self, 値: u64) {
        self.バイト列.extend_from_slice(&値.to_le_bytes());
    }

    // 有無は1バイトで書く。無いなら0、あるなら1である。
    pub(crate) fn write有無(&mut self, あるか: bool) {
        self.バイト列.push(u8::from(あるか));
    }

    pub(crate) fn try_write文字列(&mut self, 文字列: &str) -> Result<(), バイト列の読み書きError> {
        self.try_write件数(文字列.len())?;
        self.バイト列.extend_from_slice(文字列.as_bytes());
        Ok(())
    }

    // 人物1人は、識別子・名前・チャンクの番号(東西・南北)・チャンクの中の東と南の長さの順に書く。
    pub(crate) fn try_write人物(&mut self, 人物: &置いた人物) -> Result<(), バイト列の読み書きError> {
        self.try_write文字列(人物.識別子().文字列())?;
        self.try_write文字列(人物.名前().文字列())?;
        self.writeチャンクの番号(人物.置いた位置().チャンク().x());
        self.writeチャンクの番号(人物.置いた位置().チャンク().z());
        self.write長さ(人物.置いた位置().チャンクの中の位置().東へ測った長さ());
        self.write長さ(人物.置いた位置().チャンクの中の位置().南へ測った長さ());
        Ok(())
    }

    pub(crate) fn writeチャンクの番号(&mut self, 番号: i32) {
        self.バイト列.extend_from_slice(&番号.to_le_bytes());
    }

    pub(crate) fn write長さ(&mut self, 長さ: メートル) {
        self.write単精度の小数(長さ.値());
    }

    pub(crate) fn write単精度の小数(&mut self, 値: f32) {
        self.バイト列.extend_from_slice(&値.to_le_bytes());
    }

    pub(crate) fn intoバイト列(self) -> Vec<u8> {
        self.バイト列
    }
}
