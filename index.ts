export function jettus({ text, func }: { text: string, func: string }) {
    return `${func}((function(){
${text}
}).toString().slice(12, -2)))`;
}