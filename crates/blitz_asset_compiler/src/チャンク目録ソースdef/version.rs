//! @explain 版ごとの形式宣言を最新のチャンク一辺へ変換する。

use blitz_engine::チャンク一辺;

use crate::error::チャンク目録のコンパイルError;

const 形式名: &str = "blitz_chunk_directory";

/// @explain @coupled 書き手が書く最新の宣言行。最新の版は2であり、版2の型が持つ版の表記を、読み手の版2の分岐と共有する。版を上げるときは、新しい版の型を足し、この関数の呼び先を替える。
pub(super) fn to最新の宣言行(一辺: チャンク一辺) -> String {
    版2の宣言::to宣言行(一辺)
}

pub(super) fn try_to最新の一辺(宣言行: &str) -> Result<チャンク一辺, チャンク目録のコンパイルError> {
    let 欄一覧: Vec<&str> = 宣言行.split_whitespace().collect();
    match 欄一覧.as_slice() {
        [形式名の欄, "1"] if *形式名の欄 == 形式名 => 版1の宣言.try_into最新(),
        [形式名の欄, 版の欄, 一辺の欄] if *形式名の欄 == 形式名 && *版の欄 == 版2の宣言::版の表記 => 版2の宣言::try_from欄(一辺の欄)?.try_into最新(),
        [形式名の欄, "1", ..] if *形式名の欄 == 形式名 => Err(チャンク目録のコンパイルError::形式宣言不正(宣言行.to_string())),
        [形式名の欄, 版の欄, ..] if *形式名の欄 == 形式名 && *版の欄 == 版2の宣言::版の表記 => Err(チャンク目録のコンパイルError::形式宣言不正(宣言行.to_string())),
        [形式名の欄, バージョン, ..] if *形式名の欄 == 形式名 => Err(チャンク目録のコンパイルError::未対応のバージョン((*バージョン).to_string())),
        _ => Err(チャンク目録のコンパイルError::形式宣言不正(宣言行.to_string())),
    }
}

struct 版1の宣言;

impl 版1の宣言 {
    fn try_into最新(self) -> Result<チャンク一辺, チャンク目録のコンパイルError> {
        チャンク一辺::try_new(100.0).map_err(チャンク目録のコンパイルError::チャンク一辺不正)
    }
}

struct 版2の宣言 {
    一辺メートル: f32,
}

impl 版2の宣言 {
    // @coupled 宣言行の第2欄に書く版の表記。書き手の宣言行と、読み手の版2の分岐が、この1つを使う。
    const 版の表記: &str = "2";

    fn to宣言行(一辺: チャンク一辺) -> String {
        format!("{形式名} {} {}\n", Self::版の表記, 一辺.f32値())
    }

    fn try_from欄(欄: &str) -> Result<Self, チャンク目録のコンパイルError> {
        let 一辺メートル = 欄.parse::<f32>().map_err(|_| チャンク目録のコンパイルError::形式宣言不正(欄.to_string()))?;
        Ok(Self { 一辺メートル })
    }

    fn try_into最新(self) -> Result<チャンク一辺, チャンク目録のコンパイルError> {
        チャンク一辺::try_new(self.一辺メートル).map_err(チャンク目録のコンパイルError::チャンク一辺不正)
    }
}
