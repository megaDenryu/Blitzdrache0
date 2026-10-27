import { 組み込み型 } from '../カラム型.ts'
import { カラム定義 } from '../カラム定義.ts'
import type { 仕様文書 } from '../仕様文書.ts'
import { バリアントを変える } from './バリアントの更新.ts'
import type { I文書コマンド } from './文書コマンド.ts'

export class カラムを追加するコマンド implements I文書コマンド {
    constructor(
        readonly シート識別子: string,
        readonly バリアント位置: number,
    ) {}

    適用する(文書: 仕様文書): 仕様文書 {
        return バリアントを変える(文書, this.シート識別子, this.バリアント位置, バリアント => {
            const 新キー = `field_${バリアント.カラム一覧.length + 1}`
            return バリアント.カラムを追加する(カラム定義.作る(新キー, 組み込み型('string')))
        })
    }
}
