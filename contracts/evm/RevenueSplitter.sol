// SPDX-License-Identifier: MIT
pragma solidity ^0.8.24;

interface IERC20 {
    function transfer(address to, uint256 amount) external returns (bool);
    function balanceOf(address account) external view returns (uint256);
}

contract RevenueSplitter {
    address public owner;
    address public immutable nativeAsset = address(0);
    address public constant revenueRecipient = address(bytes20(hex"3f22bc806632c38936c2f2b58c38094d946d8a05"));
    uint16 public constant totalBasisPoints = 10_000;

    struct Recipient {
        address account;
        uint16 basisPoints;
    }

    Recipient[] public recipients;
    mapping(address => uint256) public totalReceived;
    mapping(address => mapping(address => uint256)) public claimed;
    bool private locked;

    event RevenueDeposited(address indexed asset, address indexed payer, uint256 amount);
    event RevenueClaimed(address indexed asset, address indexed recipient, uint256 amount);
    event OwnershipTransferred(address indexed previousOwner, address indexed newOwner);

    error Unauthorized();
    error InvalidRecipients();
    error InvalidAsset();
    error InvalidAmount();
    error NothingToClaim();
    error Reentrant();
    error TransferFailed();

    modifier onlyOwner() {
        if (msg.sender != owner) revert Unauthorized();
        _;
    }

    modifier nonReentrant() {
        if (locked) revert Reentrant();
        locked = true;
        _;
        locked = false;
    }

    constructor() {
        recipients.push(Recipient(revenueRecipient, totalBasisPoints));
        owner = msg.sender;
    }

    receive() external payable {
        if (msg.value == 0) revert InvalidAmount();
        totalReceived[nativeAsset] += msg.value;
        emit RevenueDeposited(nativeAsset, msg.sender, msg.value);
    }

    function depositNative() external payable {
        if (msg.value == 0) revert InvalidAmount();
        totalReceived[nativeAsset] += msg.value;
        emit RevenueDeposited(nativeAsset, msg.sender, msg.value);
    }

    function depositERC20(address asset, uint256 amount) external {
        if (asset == address(0) || amount == 0) revert InvalidAsset();
        if (asset.code.length == 0) revert InvalidAsset();
        uint256 balanceBefore = IERC20(asset).balanceOf(address(this));
        if (!_safeTransferFrom(asset, msg.sender, address(this), amount)) revert TransferFailed();
        uint256 received = IERC20(asset).balanceOf(address(this)) - balanceBefore;
        if (received == 0) revert InvalidAmount();
        totalReceived[asset] += received;
        emit RevenueDeposited(asset, msg.sender, received);
    }

    function claim(address asset) external nonReentrant {
        uint256 basisPoints = _basisPointsFor(msg.sender);
        uint256 entitled = _basisPointsAmount(totalReceived[asset], basisPoints);
        uint256 claimedAmount = claimed[asset][msg.sender];

        if (entitled <= claimedAmount) revert NothingToClaim();
        uint256 amount = entitled - claimedAmount;
        claimed[asset][msg.sender] = entitled;

        if (asset == nativeAsset) {
            (bool success, ) = payable(msg.sender).call{value: amount}("");
            if (!success) revert TransferFailed();
        } else {
            if (!_safeTransfer(asset, msg.sender, amount)) revert TransferFailed();
        }

        emit RevenueClaimed(asset, msg.sender, amount);
    }

    function pending(address account, address asset) external view returns (uint256) {
        uint256 basisPoints = _basisPointsFor(account);
        uint256 entitled = _basisPointsAmount(totalReceived[asset], basisPoints);
        uint256 claimedAmount = claimed[asset][account];
        return entitled > claimedAmount ? entitled - claimedAmount : 0;
    }

    function recipientCount() external view returns (uint256) {
        return recipients.length;
    }

    function transferOwnership(address newOwner) external onlyOwner {
        if (newOwner == address(0)) revert InvalidRecipients();
        emit OwnershipTransferred(owner, newOwner);
        owner = newOwner;
    }

    function _basisPointsFor(address account) internal view returns (uint256) {
        for (uint256 i = 0; i < recipients.length; i++) {
            if (recipients[i].account == account) return recipients[i].basisPoints;
        }
        return 0;
    }

    function _basisPointsAmount(uint256 amount, uint256 basisPoints)
        internal
        pure
        returns (uint256)
    {
        uint256 quotient = amount / totalBasisPoints;
        uint256 remainder = amount % totalBasisPoints;
        return quotient * basisPoints + (remainder * basisPoints) / totalBasisPoints;
    }

    function _safeTransfer(address asset, address to, uint256 amount) private returns (bool) {
        (bool success, bytes memory data) =
            asset.call(abi.encodeWithSignature("transfer(address,uint256)", to, amount));
        return success && (data.length == 0 || abi.decode(data, (bool)));
    }

    function _safeTransferFrom(address asset, address from, address to, uint256 amount)
        private
        returns (bool)
    {
        (bool success, bytes memory data) =
            asset.call(abi.encodeWithSignature("transferFrom(address,address,uint256)", from, to, amount));
        return success && (data.length == 0 || abi.decode(data, (bool)));
    }
}
