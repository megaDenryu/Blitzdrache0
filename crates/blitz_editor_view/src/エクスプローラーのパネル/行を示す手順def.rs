//! @explain @rejected @purpose 行を示す手順: エクスプローラーの木で、プロジェクトの中の1つの項目の行を示すために、どのフォルダーを開き、絞り込みを消すかを、中身と絞り込みの文字から決める。
//! 示すとは、親のフォルダーを全部開いて行を選ぶことである。行を見える所へ動かすことは、画面の部品のライブラリにその操作が無いのでしない。

use super::エクスプローラーの中身def::エクスプローラーの中身;

/// @proof 行を示す手順とは、示す項目の行の表記と、その行が見えるために開くフォルダーの表記と、絞り込みを消すかの組のことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct 行を示す手順 {
    行の表記: String,
    開くフォルダーlist: Vec<String>,
    絞り込みを消すか: bool,
}

impl 行を示す手順 {
    /// @contract 絞り込むと一致するファイルの親しか出ない。空のフォルダーでは名前が一致しても解除が必要。
    pub(super) fn find行を示す(表記: &str, 中身: &エクスプローラーの中身, 絞り込み: &str) -> Option<Self> {
        let フォルダーか = 中身.findフォルダー(表記).is_some();
        if !フォルダーか && 中身.findファイル(表記).is_none() {
            return None;
        }
        Some(Self {
            行の表記: 表記.to_owned(),
            開くフォルダーlist: 親のフォルダーの表記list(表記),
            絞り込みを消すか: !絞り込み.is_empty() && (フォルダーか || !表記.to_lowercase().contains(&絞り込み.to_lowercase())),
        })
    }

    pub(super) fn 行の表記(&self) -> &str {
        &self.行の表記
    }

    /// @contract 開くフォルダーの表記。根に近い順である。
    pub(super) fn 開くフォルダーlist(&self) -> &[String] {
        &self.開くフォルダーlist
    }

    pub(super) fn 絞り込みを消すか(&self) -> bool {
        self.絞り込みを消すか
    }
}

// @explain 斜線で区切った表記の、親のフォルダーの表記を、根に近い順に全部。
fn 親のフォルダーの表記list(表記: &str) -> Vec<String> {
    表記.match_indices('/').map(|(位置, _)| 表記[..位置].to_owned()).collect()
}
