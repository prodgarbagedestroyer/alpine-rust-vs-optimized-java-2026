package com.example.orders.model;

import java.util.List;

public record CreateOrderRequest(
    String customerId,
    List<OrderItem> items,
    String shippingAddress
) {}
