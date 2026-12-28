"use strict";
var __importDefault = (this && this.__importDefault) || function (mod) {
    return (mod && mod.__esModule) ? mod : { "default": mod };
};
Object.defineProperty(exports, "__esModule", { value: true });
const node_test_1 = __importDefault(require("node:test"));
const node_assert_1 = __importDefault(require("node:assert"));
const index_js_1 = require("./index.js");
(0, node_test_1.default)('validateGovernanceIntent accepts valid intent', () => {
    const json = JSON.stringify({ action: 'execute', payload: { id: 1 }, timestamp: 1730400000 });
    const res = (0, index_js_1.validateGovernanceIntent)(json);
    node_assert_1.default.strictEqual(res.action, 'execute');
    node_assert_1.default.strictEqual(res.timestamp, 1730400000);
});
(0, node_test_1.default)('validateGovernanceIntent rejects malformed intent', () => {
    node_assert_1.default.throws(() => {
        (0, index_js_1.validateGovernanceIntent)(JSON.stringify({ action: 'test' }));
    }, /Malformed governance intent structure/);
});
