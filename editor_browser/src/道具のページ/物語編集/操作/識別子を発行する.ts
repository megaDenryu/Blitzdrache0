// 章・ブロック・登場人物の識別子を、ブラウザで新しく発行する。16進に直した乱数に接頭辞を付ける。
// crypto.randomUUID を使わないのは、HTTPS か localhost でしか定義されず、スマホが IP アドレスへ http でつなぐ形で落ちるためである。
function 乱数を16進で書く(): string {
    const 乱数 = crypto.getRandomValues(new Uint8Array(16))
    return Array.from(乱数, (バイト) => バイト.toString(16).padStart(2, '0')).join('')
}

export function 章の識別子を発行する(): string {
    return `ch_${乱数を16進で書く()}`
}

export function ブロックの識別子を発行する(): string {
    return `bl_${乱数を16進で書く()}`
}

export function 登場人物の識別子を発行する(): string {
    return `cast_${乱数を16進で書く()}`
}
