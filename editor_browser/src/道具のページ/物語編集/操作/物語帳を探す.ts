import type {
    ブロックの中身の表示用の素データ,
    ブロックの表示用の素データ,
    登場人物の表示用の素データ,
    章の表示用の素データ,
    物語帳の表示用の素データ,
} from '../../../生成/物語編集.ts'

// ブロックの所在とは、ブロックと、それが属する章と、章の本文の中の並びの位置のことである。
export interface ブロックの所在 {
    readonly 章: 章の表示用の素データ
    readonly 位置: number
    readonly ブロック: ブロックの表示用の素データ
}

export function 章を探す(帳: 物語帳の表示用の素データ, 識別子: string): 章の表示用の素データ | undefined {
    return 帳.章list.find((章) => 章.識別子 === 識別子)
}

export function ブロックを探す(帳: 物語帳の表示用の素データ, 識別子: string): ブロックの所在 | undefined {
    for (const 章 of 帳.章list) {
        const 位置 = 章.本文.findIndex((ブロック) => ブロック.識別子 === 識別子)
        if (位置 >= 0) return { 章, 位置, ブロック: 章.本文[位置] }
    }
    return undefined
}

export function 登場人物を探す(帳: 物語帳の表示用の素データ, 識別子: string): 登場人物の表示用の素データ | undefined {
    return 帳.登場人物list.find((登場人物) => 登場人物.識別子 === 識別子)
}

// 場面区切りは文を持たないため undefined を返す。
export function ブロックの文を読む(中身: ブロックの中身の表示用の素データ): string | undefined {
    return 中身.種類 === '場面区切り' ? undefined : 中身.文
}
