import { 組み込み型 } from '../カラム型.ts'
import { カラム定義 } from '../カラム定義.ts'
import { バリアント定義 } from '../バリアント定義.ts'
import { シートを更新する, type 仕様ファイル } from '../仕様ファイル.ts'
import type { Iファイルコマンド } from './ファイルコマンド.ts'

export class バリアントを追加するコマンド implements Iファイルコマンド {
    constructor(
        readonly シート識別子: string,
    ) {}

    適用する(ファイル: 仕様ファイル): 仕様ファイル {
        return シートを更新する(ファイル, this.シート識別子, シート => {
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
