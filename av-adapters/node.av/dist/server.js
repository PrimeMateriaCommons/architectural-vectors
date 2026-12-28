"use strict";
Object.defineProperty(exports, "__esModule", { value: true });
exports.validatePayload = validatePayload;
const node_http_1 = require("node:http");
function validatePayload(body) {
    try {
        const parsed = JSON.parse(body);
        if (!parsed.event || typeof parsed.timestamp !== 'number') {
            throw new Error('Invalid payload structure');
        }
        return parsed;
    }
    catch (err) {
        throw new Error(`Payload validation failed: ${err.message}`);
    }
}
const server = (0, node_http_1.createServer)((req, res) => {
    if (req.method === 'POST' && req.url === '/webhook') {
        let body = '';
        req.on('data', chunk => {
            body += chunk;
        });
        req.on('end', () => {
            try {
                const payload = validatePayload(body);
                console.log(`[PrismNODE] Verified webhook event: ${payload.event} at ${payload.timestamp}`);
                res.writeHead(200, { 'Content-Type': 'application/json' });
                res.end(JSON.stringify({ status: 'success', verified: true, received: payload }));
            }
            catch (err) {
                res.writeHead(400, { 'Content-Type': 'application/json' });
                res.end(JSON.stringify({ status: 'error', error: err.message }));
            }
        });
    }
    else if (req.method === 'GET' && req.url === '/health') {
        res.writeHead(200, { 'Content-Type': 'application/json' });
        res.end(JSON.stringify({ status: 'healthy', service: 'PrismNODE' }));
    }
    else {
        res.writeHead(404, { 'Content-Type': 'application/json' });
        res.end(JSON.stringify({ error: 'Not Found' }));
    }
});
if (process.env.NODE_ENV !== 'test') {
    const PORT = process.env.PORT || 7777;
    server.listen(PORT, () => {
        console.log(`PrismNODE production server running on http://localhost:${PORT}`);
    });
}
exports.default = server;
