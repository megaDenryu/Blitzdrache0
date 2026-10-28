import type { 値オブジェクト素データ } from '../../../生成/仕様編集.ts'

export interface 型の選択肢 {
    readonly 値: string
    readonly 表示: string
}

const 先頭の組み込み: readonly 型の選択肢[] = [
    { 値: 'autoid', 表示: '自動ID (AutoId)' },
    { 値: 'image', 表示: '画像 (Image)' },
    { 値: 'audio', 表示: '音声 (Audio)' },
    { 値: 'video', 表示: '動画 (Video)' },
]

const 末尾の組み込み: readonly 型の選択肢[] = [
    { 値: 'string', 表示: 'string (文字列)' },
    { 値: 'number', 表示: 'number (数値)' },
    { 値: 'boolean', 表示: 'boolean (真偽値)' },
    { 値: 'enum', 表示: 'インラインEnum' },
]

// カラムの型の選択肢を、組み込みの型と、シートの値オブジェクトから作る。
// 今の型がどれにも当たらないとき(消えた値オブジェクトを指しているとき)は、今の型を「未定義」として末尾に足し、選択欄が別の型を見せないようにする。
export function カラム型の選択肢を作る(今の型名: string, 値オブジェクト: readonly 値オブジェクト素データ[]): readonly 型の選択肢[] {
    const 独自の型 = 値オブジェクト.map((定義) => ({ 値: 定義.name, 表示: `${定義.name} (${定義.baseType === 'enum' ? 'Enum' : 'VO'})` }))
    const 並び = [...先頭の組み込み, ...独自の型, ...末尾の組み込み]
    return 並び.some((選択肢) => 選択肢.値 === 今の型名) ? 並び : [...並び, { 値: 今の型名, 表示: `${今の型名} (未定義)` }]
}
