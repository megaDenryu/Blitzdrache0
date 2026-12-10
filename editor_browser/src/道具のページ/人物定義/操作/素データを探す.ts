import type {
    つながりの相手の表示用の素データ,
    人物定義の表示用の素データ,
    会話の行の表示用の素データ,
    会話の種類の素データKind,
    場面の表示用の素データ,
} from '../../../生成/人物定義.ts'

// 位置で指す対象を、最後に映した素データから探す。位置が範囲の外なら undefined を返す。
export function つながりの相手を探す(素データ: 人物定義の表示用の素データ, 番号: number): つながりの相手の表示用の素データ | undefined {
    return 素データ.つながりlist[番号]
}

export function 場面を探す(素データ: 人物定義の表示用の素データ, 番号: number): 場面の表示用の素データ | undefined {
    return 素データ.場面list[番号]
}

// もう一度話すときの会話が無い(null)場面でも、行は無いものとして undefined を返す。
export function 会話の行を探す(素データ: 人物定義の表示用の素データ, 場面: number, 会話の種類: 会話の種類の素データKind, 行: number): 会話の行の表示用の素データ | undefined {
    const 対象 = 場面を探す(素データ, 場面)
    const 行List = 会話の種類 === '最初の会話' ? 対象?.会話 : 対象?.もう一度話すときの会話
    return 行List?.[行]
}
