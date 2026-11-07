import { バリアントを変える } from './バリアントの更新.ts'
import type { 仕様ファイル } from '../仕様ファイル.ts'
import type { Iファイルコマンド } from './ファイルコマンド.ts'

export class カラムを削除するコマンド implements Iファイルコマンド {
    constructor(
        readonly シート識別子: string,
        readonly バリアント位置: number,
        readonly カラム位置: number,
    ) {}

    適用する(ファイル: 仕様ファイル): 仕様ファイル {
        return バリアントを変える(ファイル, this.シート識別子, this.バリアント位置, バリアント => バリアント.カラムを削除する(this.カラム位置))
    }
}
