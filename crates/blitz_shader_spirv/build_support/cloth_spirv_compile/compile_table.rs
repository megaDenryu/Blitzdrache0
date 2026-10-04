//! 布シェーダーのソース、エントリポイント、出力ファイル名の対応表。
//! 表の1行が1ソースファイルであり、エントリ名とステージの組み合わせは3通りしかないため、生成関数で組み立てる。

use super::super::slangc_entry_compile::エントリ指定;

pub(super) const コンパイル表: [(&str, &[エントリ指定]); 11] = [
    (
        "cloth_step.slang",
        &[
            コンピュートのエントリを組み立てる("interventionMain", super::super::埋め込みシェーダーの宣言::布の介入),
            コンピュートのエントリを組み立てる("integrateMain", super::super::埋め込みシェーダーの宣言::布の積分),
        ],
    ),
    (
        "cloth_target.slang",
        &[
            コンピュートのエントリを組み立てる("targetUpdateMain", super::super::埋め込みシェーダーの宣言::布の目標の確定),
            コンピュートのエントリを組み立てる("targetConstraintMain", super::super::埋め込みシェーダーの宣言::布の目標拘束),
        ],
    ),
    (
        "cloth_constraint.slang",
        &[
            コンピュートのエントリを組み立てる("lambdaClearMain", super::super::埋め込みシェーダーの宣言::布の乗数零化),
            コンピュートのエントリを組み立てる("constraintMain", super::super::埋め込みシェーダーの宣言::布の拘束),
        ],
    ),
    ("cloth_bending.slang", &[コンピュートのエントリを組み立てる("bendingConstraintMain", super::super::埋め込みシェーダーの宣言::布の曲げ拘束)]),
    (
        "cloth_hash.slang",
        &[
            コンピュートのエントリを組み立てる("hashClearMain", super::super::埋め込みシェーダーの宣言::布のハッシュ消去),
            コンピュートのエントリを組み立てる("hashStoreMain", super::super::埋め込みシェーダーの宣言::布のハッシュ格納),
        ],
    ),
    ("cloth_separate.slang", &[コンピュートのエントリを組み立てる("separateMain", super::super::埋め込みシェーダーの宣言::布の分離)]),
    (
        "cloth_finish.slang",
        &[
            コンピュートのエントリを組み立てる("collisionPushOutMain", super::super::埋め込みシェーダーの宣言::布の床とカプセルの押し出し),
            コンピュートのエントリを組み立てる("finishMain", super::super::埋め込みシェーダーの宣言::布の仕上げ),
        ],
    ),
    ("cloth_vertex.slang", &[コンピュートのエントリを組み立てる("vertexGenMain", super::super::埋め込みシェーダーの宣言::布の頂点生成)]),
    (
        "cloth_draw.slang",
        &[
            頂点のエントリを組み立てる(super::super::埋め込みシェーダーの宣言::布の描画頂点),
            画素段のエントリを組み立てる(super::super::埋め込みシェーダーの宣言::布の描画画素段),
        ],
    ),
    ("cloth_draw_distant_environment.slang", &[画素段のエントリを組み立てる(super::super::埋め込みシェーダーの宣言::布の遠方環境の描画画素段)]),
    (
        "cloth_shadow.slang",
        &[
            頂点のエントリを組み立てる(super::super::埋め込みシェーダーの宣言::布のシャドウ頂点),
            画素段のエントリを組み立てる(super::super::埋め込みシェーダーの宣言::布のシャドウ画素段),
        ],
    ),
];

const fn コンピュートのエントリを組み立てる(エントリ名: &'static str, 出力ファイル名: &'static str) -> エントリ指定 {
    エントリ指定 {
        エントリ名,
        ステージ: "compute",
        出力ファイル名,
    }
}

const fn 頂点のエントリを組み立てる(出力ファイル名: &'static str) -> エントリ指定 {
    エントリ指定 {
        エントリ名: "vertexMain",
        ステージ: "vertex",
        出力ファイル名,
    }
}

const fn 画素段のエントリを組み立てる(出力ファイル名: &'static str) -> エントリ指定 {
    エントリ指定 {
        エントリ名: "fragmentMain",
        ステージ: "fragment",
        出力ファイル名,
    }
}
