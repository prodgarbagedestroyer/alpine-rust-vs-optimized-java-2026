package com.example.orders.model;

import java.time.Instant;
import java.util.List;

public record OrderResponse(
    String orderId,
    String customerId,
    List<OrderItem> items,
    String shippingAddress,
    long totalCents,
    String status,
    String createdAt,
    String cancelledAt
) {
    public static OrderResponse fromOrder(Order order) {
        return new OrderResponse(
            order.getOrderId(),
            order.getCustomerId(),
            order.getItems(),
            order.getShippingAddress(),
            order.getTotalCents(),
            order.getStatus(),
            order.getCreatedAt().toString(),
            order.getCancelledAt() != null ? order.getCancelledAt().toString() : null
        );
    }
}
