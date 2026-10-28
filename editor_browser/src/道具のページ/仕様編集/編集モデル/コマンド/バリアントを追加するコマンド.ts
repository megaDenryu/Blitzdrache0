import { 組み込み型 } from '../カラム型.ts'
import { カラム定義 } from '../カラム定義.ts'
import { バリアント定義 } from '../バリアント定義.ts'
import { シートを更新する, type 仕様文書 } from '../仕様文書.ts'
import type { I文書コマンド } from './文書コマンド.ts'

export class バリアントを追加するコマンド implements I文書コマンド {
    constructor(
        readonly シート識別子: string,
    ) {}

    適用する(文書: 仕様文書): 仕様文書 {
        return シートを更新する(文書, this.シート識別子, シート => {
            const 新タグ = `Variant${シート.バリアント一覧.length + 1}`
            const 新バリアント = バリアント定義.作る(
                新タグ,
                [カラム定義.作る('id', 組み込み型('autoid'), 'No.')],
                [],
            )
            return シート.バリアントを追加する(新バリアント)
        })
    }
}
