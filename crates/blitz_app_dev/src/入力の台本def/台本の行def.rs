//! @explain @contract 台本の行: 台本の1行を解析した、描画機会の番号と、その描画機会に与える操作の組。行の形は「描画機会の番号 操作 キー」であり、操作の語の対応はこのファイルの1か所が持つ。

use blitz_app::キーの操作;
use blitz_design::{MValueObject, M不変Data};
use winit::keyboard::KeyCode;

use super::キーの名前::findキー;
use super::入力の台本のparseError;
use super::台本の描画機会の番号def::台本の描画機会の番号;

/// @explain 台本の行の操作とは、1つのキーを押すか、離すか、同じ描画機会のうちに押して離すかの区別のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum 台本の行の操作 {
    押す,
    離す,
    押して離す, // 同じ描画機会に押して離す。押下を旗で覚えるキー(Enter・Escape・Space・F4〜F8)だけが1回の押下として届き、矢印キー・ShiftLeft・KeyW・KeyA・KeyS・KeyD・KeyQ・KeyE は何も起きない
}

impl M不変Data for 台本の行の操作 {}
impl MValueObject for 台本の行の操作 {}

/// @explain 台本の行とは、キーの操作を与える描画機会の番号と、そのときに与える操作と、操作するキーの組のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct 台本の行 {
    描画機会: 台本の描画機会の番号,
    操作: 台本の行の操作,
    キー: KeyCode,
}

impl M不変Data for 台本の行 {}
impl MValueObject for 台本の行 {}

impl 台本の行 {
    /// @explain 行番号(1から数える)の行を解析する。空の行と `#` で始まる行は、有効な行ではないため `None` を返す。
    pub(super) fn try_parse行(行番号: usize, 行: &str) -> Result<Option<Self>, 入力の台本のparseError> {
        let 中身 = 行.trim();
        if 中身.is_empty() || 中身.starts_with('#') {
            return Ok(None);
        }
        let 読めない = || 入力の台本のparseError::from行番号と行(行番号, 中身);
        let 語list: Vec<&str> = 中身.split_whitespace().collect();
        let &[番号の語, 操作の語, キーの語] = 語list.as_slice() else {
            return Err(読めない());
        };
        let 番号 = 番号の語.parse::<u64>().map_err(|_| 読めない())?;
        let 操作 = match 操作の語 {
            "押す" => 台本の行の操作::押す,
            "離す" => 台本の行の操作::離す,
            "押して離す" => 台本の行の操作::押して離す,
            _ => return Err(読めない()),
        };
        let キー = findキー(キーの語).ok_or_else(読めない)?;
        Ok(Some(Self {
            描画機会: 台本の描画機会の番号::from番号(番号),
            操作,
            キー,
        }))
    }

    pub(super) fn 描画機会(&self) -> 台本の描画機会の番号 {
        self.描画機会
    }

    /// @explain この行が与えるキーの操作を、与える順に返す。押して離すは、押す・離すの2つになる。
    pub(super) fn toキーの操作list(&self) -> Vec<キーの操作> {
        match self.操作 {
            台本の行の操作::押す => vec![キーの操作::押す(self.キー)],
            台本の行の操作::離す => vec![キーの操作::離す(self.キー)],
            台本の行の操作::押して離す => vec![キーの操作::押す(self.キー), キーの操作::離す(self.キー)],
        }
    }
}
