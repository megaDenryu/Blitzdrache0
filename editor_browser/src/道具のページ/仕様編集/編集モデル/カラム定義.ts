import { 組み込みのどれかか, type カラム型 } from './カラム型.ts'

// カラム定義とは、テーブルの列1本の名前・型・付随設定を持つ不変モデルのことである。
// プレフィックスは自動IDのときだけ、列挙選択肢はインラインEnumのときだけ意味を持つ。
// 型が変わったときに意味を失った付随設定を残さないよう、更新はこのクラスで整える。

export interface カラム差分 {
    readonly キー?: string
    readonly 型?: カラム型
    readonly プレフィックス?: string
    readonly 列挙選択肢?: readonly string[]
}

const 既定の列挙選択肢: readonly string[] = ['選択肢A', '選択肢B']

export class カラム定義 {
    constructor(
        readonly キー: string,
        readonly 型: カラム型,
        readonly プレフィックス?: string,
        readonly 列挙選択肢?: readonly string[],
    ) {}

    static 作る(
        キー: string,
        型: カラム型,
        プレフィックス?: string,
        列挙選択肢?: readonly string[],
    ): カラム定義 {
        return new カラム定義(キー, 型, プレフィックス, 列挙選択肢)
    }

    更新する(差分: カラム差分): カラム定義 {
        const 新型 = 差分.型 ?? this.型
        const 新プレフィックス = 組み込みのどれかか(新型, 'autoid')
            ? (差分.プレフィックス ?? this.プレフィックス)
            : undefined
        const 新列挙選択肢 = 組み込みのどれかか(新型, 'enum')
            ? (差分.列挙選択肢 ?? this.列挙選択肢 ?? 既定の列挙選択肢)
            : undefined
        return new カラム定義(差分.キー ?? this.キー, 新型, 新プレフィックス, 新列挙選択肢)
    }
}
