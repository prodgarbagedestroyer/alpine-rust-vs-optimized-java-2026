package com.example.orders.service;

import com.example.orders.model.Order;
import com.example.orders.model.CreateOrderRequest;
import com.example.orders.model.OrderItem;

import java.util.*;
import java.util.concurrent.ConcurrentHashMap;
import java.util.concurrent.atomic.AtomicLong;
import java.util.concurrent.atomic.LongAdder;
import java.util.stream.Collectors;

public class OrderService {
    private final ConcurrentHashMap<String, Order> orders = new ConcurrentHashMap<>();
    private final AtomicLong orderCounter = new AtomicLong(0);
    private final LongAdder totalProcessingMs = new LongAdder();
    private final LongAdder processedCount = new LongAdder();

    public Order createOrder(CreateOrderRequest request) {
        validateOrder(request);

        Order order = new Order(
            request.customerId(),
            request.items(),
            request.shippingAddress()
        );

        long start = System.nanoTime();
        orders.put(order.getOrderId(), order);
        orderCounter.incrementAndGet();
        long processingMs = (System.nanoTime() - start) / 1_000_000;

        totalProcessingMs.add(processingMs);
        processedCount.increment();

        return order;
    }

    public Optional<Order> getOrder(String id) {
        return Optional.ofNullable(orders.get(id));
    }

    public List<Order> listOrders(int limit, int offset) {
        List<Order> all = new ArrayList<>(orders.values());
        int end = Math.min(offset + limit, all.size());
        return all.subList(
            Math.min(offset, all.size()),
            end
        );
    }

    public int totalOrders() {
        return orders.size();
    }

    public boolean cancelOrder(String id) {
        Order order = orders.get(id);
        if (order == null) {
            return false;
        }
        if ("cancelled".equals(order.getStatus())) {
            throw new IllegalStateException("order already cancelled");
        }
        order.cancel();
        return true;
    }

    public long getTotalOrders() {
        return orderCounter.get();
    }

    public double getAvgProcessingMs() {
        long count = processedCount.sum();
        if (count == 0) return 0.0;
        return (double) totalProcessingMs.sum() / count;
    }

    private void validateOrder(CreateOrderRequest request) {
        if (request.customerId() == null || request.customerId().length() < 3) {
            throw new IllegalArgumentException("customer_id must be at least 3 characters");
        }
        if (request.items() == null || request.items().isEmpty() || request.items().size() > 10) {
            throw new IllegalArgumentException("items must have between 1 and 10 items");
        }
        for (OrderItem item : request.items()) {
            if (item.quantity() < 1 || item.quantity() > 100) {
                throw new IllegalArgumentException("item quantity must be between 1 and 100");
            }
            if (item.priceCents() <= 0) {
                throw new IllegalArgumentException("item price_cents must be greater than 0");
            }
        }
        if (request.shippingAddress() == null || request.shippingAddress().isEmpty()) {
            throw new IllegalArgumentException("shipping_address is required");
        }
    }
}
