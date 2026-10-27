import type { 仕様編集の操作係 } from '../操作/仕様編集の操作係.ts'
import type { 仕様編集のページの状態 } from '../ページの状態/index.ts'
import { 文字の欄 } from '../文字の欄/文字の欄.ts'
import { 選択の欄 } from '../文字の欄/選択の欄.ts'
import { メディアの欄 } from './メディアの欄.ts'
import type { セルの種類 } from './セルの種類.ts'
import { 自動IDのセル } from './自動IDのセル.ts'

// 行のセルとは、データの表の1行の、カラム1つぶんのセルのことである。種類ごとの部品のどれかであり、どれも同じ形の映すを持つ。
export type 行のセル = 自動IDのセル | 文字の欄 | 選択の欄 | メディアの欄

export function セルを作る(種類: セルの種類, 状態: 仕様編集のページの状態, 操作: 仕様編集の操作係): 行のセル {
    switch (種類.区分) {
        case '自動ID':
            return new 自動IDのセル()
        case 'メディア':
            return new メディアの欄(状態, 操作, 種類.種別)
        case '選択':
            return new 選択の欄(状態, 種類.選択肢List)
        case '文字列':
            return new 文字の欄(状態)
    }
}
