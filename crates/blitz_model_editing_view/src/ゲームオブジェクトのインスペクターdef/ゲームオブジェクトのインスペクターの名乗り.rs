//! @explain @contract ゲームオブジェクトのインスペクターの名乗り: ゲームオブジェクトのインスペクターが、「表示」の「パネル」の行・新しく作る行と開く行・タブの題名・既定の隣のために名乗る値。層6は、ファイルを映すパネルを登録するときに、ゲームオブジェクトのインスペクターの値の型から、この名乗りを受け取る(`ファイルを映すパネルの値::名乗り`)。
//! 識別子 `prefab_game_object_inspector` と保存キー(`new_prefab_in_game_object_inspector`・`open_prefab_in_game_object_inspector`・`open_game_object_inspector_panel`)は、並べ方とツールバーの構成へ保存する値であり、一度出したら変えない。
//! 新しく作る行と開く行は、作った・開いたプレハブをゲームオブジェクトのインスペクターに映す。初めて起動したときのツールバーへは置かない。閉じたときの隣が無ければ、右の列のインスペクターの枠へ足す。

use blitz_editor_view::{パネルの番号, ファイルを映すパネルの名乗り, ファイルを映すパネルの識別子, 保存キー, 名乗りの行の文言と保存キー};

/// @explain ゲームオブジェクトのインスペクターの名乗り。タブの題名は「ゲームオブジェクト」である。
pub(crate) const ゲームオブジェクトのインスペクターの名乗り: ファイルを映すパネルの名乗り = ファイルを映すパネルの名乗り::from識別子と題名と3つの行(
    ファイルを映すパネルの識別子::fromキー("prefab_game_object_inspector"),
    "ゲームオブジェクト",
    名乗りの行の文言と保存キー::from文言と保存キー("プレハブを新しく作る", 保存キー::from表記("new_prefab_in_game_object_inspector")),
    名乗りの行の文言と保存キー::from文言と保存キー("プレハブを開く", 保存キー::from表記("open_prefab_in_game_object_inspector")),
    保存キー::from表記("open_game_object_inspector_panel"),
)
.with既定の隣(パネルの番号::インスペクター);
