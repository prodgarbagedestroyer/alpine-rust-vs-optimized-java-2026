package com.example.orders.model;

public record CancelResponse(
    String orderId,
    String status,
    String cancelledAt
) {}
