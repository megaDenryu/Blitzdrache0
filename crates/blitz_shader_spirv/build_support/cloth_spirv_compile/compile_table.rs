//! cloth_step.slang・cloth_target.slang・cloth_constraint.slang・cloth_bending.slang・cloth_hash.slang・cloth_separate.slang・cloth_finish.slang・cloth_vertex.slang・cloth_draw.slang・cloth_draw_distant_environment.slang・cloth_shadow.slangの入力とコンパイル入口と出力名の対応表。

use super::super::{エントリ指定::エントリ指定, コンパイル対象::コンパイル対象, シェーダーのソースファイル名::シェーダーのソースファイル名};

pub(in crate::build_support) const コンパイル表: [コンパイル対象; 11] = [
    コンパイル対象::生成する(
        シェーダーのソースファイル名::生成する("cloth_step.slang"),
        &[
            エントリ指定::コンピュートを指定する("interventionMain", super::super::埋め込みシェーダーの宣言::布の介入),
            エントリ指定::コンピュートを指定する("integrateMain", super::super::埋め込みシェーダーの宣言::布の積分),
        ],
    ),
    コンパイル対象::生成する(
        シェーダーのソースファイル名::生成する("cloth_target.slang"),
        &[
            エントリ指定::コンピュートを指定する("targetUpdateMain", super::super::埋め込みシェーダーの宣言::布の目標の確定),
            エントリ指定::コンピュートを指定する("targetConstraintMain", super::super::埋め込みシェーダーの宣言::布の目標拘束),
        ],
    ),
    コンパイル対象::生成する(
        シェーダーのソースファイル名::生成する("cloth_constraint.slang"),
        &[
            エントリ指定::コンピュートを指定する("lambdaClearMain", super::super::埋め込みシェーダーの宣言::布の乗数零化),
            エントリ指定::コンピュートを指定する("constraintMain", super::super::埋め込みシェーダーの宣言::布の拘束),
        ],
    ),
    コンパイル対象::生成する(
        シェーダーのソースファイル名::生成する("cloth_bending.slang"),
        &[エントリ指定::コンピュートを指定する("bendingConstraintMain", super::super::埋め込みシェーダーの宣言::布の曲げ拘束)],
    ),
    コンパイル対象::生成する(
        シェーダーのソースファイル名::生成する("cloth_hash.slang"),
        &[
            エントリ指定::コンピュートを指定する("hashClearMain", super::super::埋め込みシェーダーの宣言::布のハッシュ消去),
            エントリ指定::コンピュートを指定する("hashStoreMain", super::super::埋め込みシェーダーの宣言::布のハッシュ格納),
        ],
    ),
    コンパイル対象::生成する(
        シェーダーのソースファイル名::生成する("cloth_separate.slang"),
        &[エントリ指定::コンピュートを指定する("separateMain", super::super::埋め込みシェーダーの宣言::布の分離)],
    ),
    コンパイル対象::生成する(
        シェーダーのソースファイル名::生成する("cloth_finish.slang"),
        &[
            エントリ指定::コンピュートを指定する("collisionPushOutMain", super::super::埋め込みシェーダーの宣言::布の床とカプセルの押し出し),
            エントリ指定::コンピュートを指定する("finishMain", super::super::埋め込みシェーダーの宣言::布の仕上げ),
        ],
    ),
    コンパイル対象::生成する(
        シェーダーのソースファイル名::生成する("cloth_vertex.slang"),
        &[エントリ指定::コンピュートを指定する("vertexGenMain", super::super::埋め込みシェーダーの宣言::布の頂点生成)],
    ),
    コンパイル対象::生成する(
        シェーダーのソースファイル名::生成する("cloth_draw.slang"),
        &[
            エントリ指定::頂点を指定する(super::super::埋め込みシェーダーの宣言::布の描画頂点),
            エントリ指定::画素段を指定する("fragmentMain", super::super::埋め込みシェーダーの宣言::布の描画画素段),
        ],
    ),
    コンパイル対象::生成する(
        シェーダーのソースファイル名::生成する("cloth_draw_distant_environment.slang"),
        &[エントリ指定::画素段を指定する("fragmentMain", super::super::埋め込みシェーダーの宣言::布の遠方環境の描画画素段)],
    ),
    コンパイル対象::生成する(
        シェーダーのソースファイル名::生成する("cloth_shadow.slang"),
        &[
            エントリ指定::頂点を指定する(super::super::埋め込みシェーダーの宣言::布のシャドウ頂点),
            エントリ指定::画素段を指定する("fragmentMain", super::super::埋め込みシェーダーの宣言::布のシャドウ画素段),
        ],
    ),
];
