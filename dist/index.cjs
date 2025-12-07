"use strict";
Object.defineProperty(exports, "__esModule", { value: true });
exports.jettus = jettus;
function jettus({ text, func }) {
    return `${func}((function(){
${text}
}).toString().slice(12, -2)))`;
}
