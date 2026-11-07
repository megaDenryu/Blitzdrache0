import { 組み込み型 } from './カラム型.ts'
import { カラム定義 } from './カラム定義.ts'
import { バリアント定義 } from './バリアント定義.ts'
import { 仕様シート } from './仕様シート.ts'
import type { 仕様ファイル } from './仕様ファイル.ts'

// 新しい編集ファイルの中身（Rust の道具のコアが置く新しい編集ファイルと同じ1枚）。
// 見本の中身は入れない。利用者が最初に見るものが自分の仕様であるべきだからである。
export function 初期仕様ファイルを作る(): 仕様ファイル {
    return [
        仕様シート.作る(
            'sheet_1',
            '新規仕様 1',
            'NewSpec1',
            '',
            [],
            [バリアント定義.作る('DefaultVariant', [カラム定義.作る('id', 組み込み型('autoid'), 'No.')], [])],
        ),
    ]
}
