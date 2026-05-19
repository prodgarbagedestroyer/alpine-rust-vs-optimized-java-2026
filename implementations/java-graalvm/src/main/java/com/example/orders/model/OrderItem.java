package com.example.orders.model;

import java.time.Instant;
import java.util.List;

public record OrderItem(
    String productId,
    int quantity,
    long priceCents
) {}
