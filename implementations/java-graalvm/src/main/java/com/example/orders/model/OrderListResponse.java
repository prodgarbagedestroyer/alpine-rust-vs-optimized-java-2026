package com.example.orders.model;

import java.util.List;

public record OrderListResponse(
    List<OrderResponse> orders,
    int total,
    int limit,
    int offset
) {}
