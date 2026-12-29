// SPDX-License-Identifier: MIT
pragma solidity ^0.8.20;

contract NodeRegistry {
    mapping(address => bytes32) public dagRoots;
    mapping(address => uint256) public lastUpdated;

    event RootAnchored(address indexed node, bytes32 root, uint256 timestamp);

    function anchor(bytes32 root) external {
        dagRoots[msg.sender] = root;
        lastUpdated[msg.sender] = block.timestamp;
        emit RootAnchored(msg.sender, root, block.timestamp);
    }

    function verifyRoot(address node, bytes32 expectedRoot) external view returns (bool) {
        return dagRoots[node] == expectedRoot;
    }
}
