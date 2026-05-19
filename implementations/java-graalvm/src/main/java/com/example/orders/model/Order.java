package com.example.orders.model;

import java.time.Instant;
import java.util.List;
import java.util.UUID;

public class Order {
    private final String orderId;
    private final String customerId;
    private final List<OrderItem> items;
    private final String shippingAddress;
    private final long totalCents;
    private volatile String status;
    private final Instant createdAt;
    private volatile Instant cancelledAt;

    public Order(String customerId, List<OrderItem> items, String shippingAddress) {
        this.orderId = UUID.randomUUID().toString();
        this.customerId = customerId;
        this.items = items;
        this.shippingAddress = shippingAddress;
        this.totalCents = items.stream()
            .mapToLong(i -> i.priceCents() * i.quantity())
            .sum();
        this.status = "confirmed";
        this.createdAt = Instant.now();
        this.cancelledAt = null;
    }

    public String getOrderId() { return orderId; }
    public String getCustomerId() { return customerId; }
    public List<OrderItem> getItems() { return items; }
    public String getShippingAddress() { return shippingAddress; }
    public long getTotalCents() { return totalCents; }
    public String getStatus() { return status; }
    public Instant getCreatedAt() { return createdAt; }
    public Instant getCancelledAt() { return cancelledAt; }

    public void cancel() {
        this.status = "cancelled";
        this.cancelledAt = Instant.now();
    }
}
