// 値オブジェクト定義とは、シートが独自に定義する型1つ分の不変モデルのことである。
// 列挙選択肢は基底型がenumのときだけ意味を持つ。基底型が変わったときに
// 意味を失った選択肢を残さないよう、更新はこのクラスで整える。

export type 値オブジェクト基底型 = 'string' | 'number' | 'boolean' | 'enum'

export interface 値オブジェクト差分 {
    readonly 名前?: string
    readonly 基底型?: 値オブジェクト基底型
    readonly 列挙選択肢?: readonly string[]
}

const 既定の列挙選択肢: readonly string[] = ['選択肢A', '選択肢B']

export function 値オブジェクト基底型か(値: string): 値 is 値オブジェクト基底型 {
    return 値 === 'string' || 値 === 'number' || 値 === 'boolean' || 値 === 'enum'
}

export class 値オブジェクト定義 {
    constructor(
        readonly 名前: string,
        readonly 基底型: 値オブジェクト基底型,
        readonly 列挙選択肢?: readonly string[],
    ) {}

    static 作る(
        名前: string,
        基底型: 値オブジェクト基底型,
        列挙選択肢?: readonly string[],
    ): 値オブジェクト定義 {
        return new 値オブジェクト定義(名前, 基底型, 列挙選択肢)
    }

    更新する(差分: 値オブジェクト差分): 値オブジェクト定義 {
        const 新基底型 = 差分.基底型 ?? this.基底型
        const 新列挙選択肢 =
            新基底型 === 'enum'
                ? (差分.列挙選択肢 ?? this.列挙選択肢 ?? 既定の列挙選択肢)
                : undefined
        return new 値オブジェクト定義(差分.名前 ?? this.名前, 新基底型, 新列挙選択肢)
    }
}
