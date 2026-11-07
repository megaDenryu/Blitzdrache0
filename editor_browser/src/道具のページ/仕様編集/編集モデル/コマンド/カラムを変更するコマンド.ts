import type { カラム差分 } from '../カラム定義.ts'
import { バリアントを変える } from './バリアントの更新.ts'
import type { 仕様ファイル } from '../仕様ファイル.ts'
import type { Iファイルコマンド } from './ファイルコマンド.ts'

export class カラムを変更するコマンド implements Iファイルコマンド {
    constructor(
        readonly シート識別子: string,
        readonly バリアント位置: number,
        readonly カラム位置: number,
        readonly 差分: カラム差分,
    ) {}

    適用する(ファイル: 仕様ファイル): 仕様ファイル {
        return バリアントを変える(ファイル, this.シート識別子, this.バリアント位置, バリアント => バリアント.カラムを更新する(this.カラム位置, this.差分))
    }
}
