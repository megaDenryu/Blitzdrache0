import { 組み込み型 } from '../カラム型.ts'
import { カラム定義 } from '../カラム定義.ts'
import { バリアント定義 } from '../バリアント定義.ts'
import { 仕様シート } from '../仕様シート.ts'
import type { 仕様文書 } from '../仕様文書.ts'
import type { I文書コマンド } from './文書コマンド.ts'

export class シートを追加するコマンド implements I文書コマンド {
    // 識別子は呼び出し側から渡す。時刻をコマンドの中で読むと、同じ入力から同じ結果が出なくなる。
    constructor(readonly 新識別子: string) {}

    適用する(文書: 仕様文書): 仕様文書 {
        const 新番号 = 文書.length + 1
        const デフォルトバリアント = バリアント定義.作る(
            'DefaultVariant',
            [カラム定義.作る('id', 組み込み型('autoid'), 'No.')],
            [],
        )
        const 新シート = 仕様シート.作る(
            this.新識別子,
            `新規仕様 ${新番号}`,
            `NewSpec${新番号}`,
            '新しい仕様定義です。',
            [],
            [デフォルトバリアント],
        )
        return [...文書, 新シート]
    }
}
