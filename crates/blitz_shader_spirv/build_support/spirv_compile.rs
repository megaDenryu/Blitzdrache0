//! scene.slang・scene_distant_environment.slang・scene_surface_layer.slang・scene_surface_layer_distant_environment.slangの入力とコンパイル入口と出力名の対応表。

use super::{エントリ指定::エントリ指定, コンパイル対象::コンパイル対象, シェーダーのソースファイル名::シェーダーのソースファイル名};

pub(super) const コンパイル表: [コンパイル対象; 4] = [
    コンパイル対象::生成する(
        シェーダーのソースファイル名::生成する("scene.slang"),
        &[
            エントリ指定::頂点を指定する(super::埋め込みシェーダーの宣言::シーン描画の頂点),
            エントリ指定::画素段を指定する("fragmentMain", super::埋め込みシェーダーの宣言::シーン描画の画素段),
        ],
    ),
    コンパイル対象::生成する(
        シェーダーのソースファイル名::生成する("scene_distant_environment.slang"),
        &[エントリ指定::画素段を指定する("fragmentMain", super::埋め込みシェーダーの宣言::シーン描画の遠方環境の画素段)],
    ),
    コンパイル対象::生成する(
        シェーダーのソースファイル名::生成する("scene_surface_layer.slang"),
        &[エントリ指定::画素段を指定する("fragmentMain", super::埋め込みシェーダーの宣言::シーン描画の地表の層の画素段)],
    ),
    コンパイル対象::生成する(
        シェーダーのソースファイル名::生成する("scene_surface_layer_distant_environment.slang"),
        &[エントリ指定::画素段を指定する("fragmentMain", super::埋め込みシェーダーの宣言::シーン描画の地表の層の遠方環境の画素段)],
    ),
];
