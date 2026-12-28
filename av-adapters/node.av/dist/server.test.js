"use strict";
var __importDefault = (this && this.__importDefault) || function (mod) {
    return (mod && mod.__esModule) ? mod : { "default": mod };
};
Object.defineProperty(exports, "__esModule", { value: true });
const node_test_1 = __importDefault(require("node:test"));
const node_assert_1 = __importDefault(require("node:assert"));
const server_js_1 = require("./server.js");
(0, node_test_1.default)('validatePayload accepts valid webhook payload', () => {
    const json = JSON.stringify({ event: 'build.complete', timestamp: 1730400000, data: { ok: true } });
    const result = (0, server_js_1.validatePayload)(json);
    node_assert_1.default.strictEqual(result.event, 'build.complete');
    node_assert_1.default.strictEqual(result.timestamp, 1730400000);
});
(0, node_test_1.default)('validatePayload rejects invalid JSON', () => {
    node_assert_1.default.throws(() => {
        (0, server_js_1.validatePayload)('not json');
    }, /Payload validation failed/);
});
(0, node_test_1.default)('validatePayload rejects missing event or timestamp', () => {
    node_assert_1.default.throws(() => {
        (0, server_js_1.validatePayload)(JSON.stringify({ event: 'test' }));
    }, /Invalid payload structure/);
});
