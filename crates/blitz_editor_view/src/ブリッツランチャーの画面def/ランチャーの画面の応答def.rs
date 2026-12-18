use super::ランチャーcommand::ランチャーCommand;
use super::ランチャーの表示行def::ランチャーの行の番号;
use sengen_egui::{ポインタのボタン, 二次元の描画の欄の出来事};

/// @explain 画面の木が描画1回で通知する応答。層6へ求める命令か、一覧の行のポインタの出来事かの区別。
#[derive(Clone)]
pub(super) enum ランチャーの画面の応答 {
    命令(ランチャーCommand),
    行の出来事 {
        番号: ランチャーの行の番号,
        行の鍵: egui::Id,
        開けるか: bool,
        出来事: 二次元の描画の欄の出来事,
    },
}
impl ランチャーの画面の応答 {
    // @explain 行のダブルクリックだけを開く命令へ変える。1回のクリックと、ほかの出来事は命令にならない(行を選ぶ働きは `ランチャーの画面の記憶` が持つ)。
    pub(super) fn into命令(self) -> Option<ランチャーCommand> {
        match self {
            Self::命令(命令) => Some(命令),
            Self::行の出来事 { 番号, 開けるか, 出来事, .. } => {
                if let 二次元の描画の欄の出来事::押した {
                    ボタン: ポインタのボタン::左,
                    ダブルクリックの二回目か: true,
                    ..
                } = 出来事
                {
                    return 開けるか.then_some(ランチャーCommand::開く(番号));
                }
                None
            }
        }
    }
}
