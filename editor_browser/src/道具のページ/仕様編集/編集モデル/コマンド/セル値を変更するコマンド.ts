import { バリアントを変える } from './バリアントの更新.ts'
import type { 仕様文書 } from '../仕様文書.ts'
import type { I文書コマンド } from './文書コマンド.ts'

export class セル値を変更するコマンド implements I文書コマンド {
    constructor(
        readonly シート識別子: string,
        readonly バリアント位置: number,
        readonly 行位置: number,
        readonly キー: string,
        readonly 新値: string,
    ) {}

    適用する(文書: 仕様文書): 仕様文書 {
        return バリアントを変える(文書, this.シート識別子, this.バリアント位置, バリアント => バリアント.セル値を更新する(this.行位置, this.キー, this.新値))
    }
}
