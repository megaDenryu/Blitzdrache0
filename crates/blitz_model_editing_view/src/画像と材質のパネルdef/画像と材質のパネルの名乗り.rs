//! @explain @contract 画像と材質のパネルの名乗り: 画像と材質のパネルが、「表示」の「パネル」の行・新しく作る行と開く行・タブの題名のために名乗る値。層6は、ファイルを映すパネルを登録するときに、画像と材質のパネルの値の型から、この名乗りを受け取る(`ファイルを映すパネルの値::名乗り`)。
//! 識別子 `image_and_material` と保存キー(`new_model_in_image_and_material_panel`・`open_model_in_image_and_material_panel`・`open_image_and_material_panel`)は、並べ方とツールバーの構成へ保存する値であり、一度出したら変えない。
//! 新しく作る行と開く行は、作った・開いたモデルを画像と材質のパネルに映す。初めて起動したときのツールバーへは置かない。閉じたときの隣が無ければ、右の列のインスペクターの枠へ足す。

use blitz_editor_view::{パネルの番号, ファイルを映すパネルの名乗り, ファイルを映すパネルの識別子, 保存キー, 名乗りの行の文言と保存キー};

/// @explain 画像と材質のパネルの名乗り。タブの題名は「画像と材質」である。
pub(crate) const 画像と材質のパネルの名乗り: ファイルを映すパネルの名乗り = ファイルを映すパネルの名乗り::from識別子と題名と3つの行(
    ファイルを映すパネルの識別子::fromキー("image_and_material"),
    "画像と材質",
    名乗りの行の文言と保存キー::from文言と保存キー("モデルを新しく作る", 保存キー::from表記("new_model_in_image_and_material_panel")),
    名乗りの行の文言と保存キー::from文言と保存キー("モデルを開く", 保存キー::from表記("open_model_in_image_and_material_panel")),
    保存キー::from表記("open_image_and_material_panel"),
)
.with既定の隣(パネルの番号::インスペクター);
