export function jettus({ text, func }) {
    return `${func}((function(){
${text}
}).toString().slice(12, -2)))`;
}
