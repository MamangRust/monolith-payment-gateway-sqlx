DO $$
BEGIN
    -- Check if data already exists to avoid redundant inserts
    IF NOT EXISTS (SELECT 1 FROM users LIMIT 1) THEN
        
        -- ====================================================================
        -- 1. SEED ROLES
        -- ====================================================================
        RAISE NOTICE '🌱 Seeding Roles...';
        INSERT INTO roles (role_name) VALUES
        ('ROLE_ADMIN'),
        ('ROLE_MERCHANT'),
        ('ROLE_MANAGER'),
        ('ROLE_USER')
        ON CONFLICT (role_name) DO NOTHING;

        -- ====================================================================
        -- 2. SEED USERS (40 Users: 20 Active, 20 Trashed)
        -- Password: bcrypt hash of "password"
        -- ====================================================================
        RAISE NOTICE '🌱 Seeding Users...';
        INSERT INTO users (user_id, firstname, lastname, email, password, deleted_at)
        SELECT 
            i,
            'User' || i,
            'Last' || i,
            'user_' || i || '@example.com',
            '$2a$10$92IXUNpkjO0rOQ5byMi.Ye4oKoEa3Ro9llC/.og/at2.uheWG/igi',
            CASE WHEN i <= 20 THEN CURRENT_TIMESTAMP ELSE NULL END
        FROM generate_series(1, 40) as i
        ON CONFLICT (email) DO NOTHING;

        -- Reset sequence for users
        PERFORM setval('users_user_id_seq', (SELECT MAX(user_id) FROM users));

        -- ====================================================================
        -- 3. SEED USER ROLES
        -- ====================================================================
        RAISE NOTICE '🌱 Seeding User Roles...';
        INSERT INTO user_roles (user_id, role_id)
        SELECT u.user_id, r.role_id
        FROM users u
        CROSS JOIN roles r
        WHERE u.user_id = 1 AND r.role_name = 'ROLE_ADMIN'
        ON CONFLICT DO NOTHING;

        INSERT INTO user_roles (user_id, role_id)
        SELECT u.user_id, r.role_id
        FROM users u
        CROSS JOIN roles r
        WHERE u.user_id BETWEEN 2 AND 10 AND r.role_name = 'ROLE_MERCHANT'
        ON CONFLICT DO NOTHING;

        INSERT INTO user_roles (user_id, role_id)
        SELECT u.user_id, r.role_id
        FROM users u
        CROSS JOIN roles r
        WHERE u.user_id > 10 AND r.role_name = 'ROLE_USER'
        ON CONFLICT DO NOTHING;

        -- ====================================================================
        -- 4. SEED CARDS (40 Cards: 20 Active, 20 Trashed)
        -- ====================================================================
        RAISE NOTICE '🌱 Seeding Cards...';
        INSERT INTO cards (card_id, user_id, card_number, card_type, expire_date, cvv, card_provider, deleted_at)
        SELECT 
            i,
            i,
            LPAD((5234810000000000 + i)::TEXT, 16, '0'),
            CASE WHEN i % 2 = 0 THEN 'debit' ELSE 'credit' END,
            (CURRENT_DATE + INTERVAL '5 years')::DATE,
            LPAD((100 + (i % 900))::TEXT, 3, '0'),
            CASE (i % 3)
                WHEN 0 THEN 'bri'
                WHEN 1 THEN 'mandiri'
                ELSE 'bni'
            END,
            CASE WHEN i > 20 THEN CURRENT_TIMESTAMP ELSE NULL END
        FROM generate_series(1, 40) as i
        ON CONFLICT (card_number) DO NOTHING;

        -- Reset sequence for cards
        PERFORM setval('cards_card_id_seq', (SELECT MAX(card_id) FROM cards));

        -- ====================================================================
        -- 5. SEED SALDOS (40 Saldos: 20 Active, 20 Trashed)
        -- ====================================================================
        RAISE NOTICE '🌱 Seeding Saldos...';
        INSERT INTO saldos (saldo_id, card_number, total_balance, withdraw_amount, deleted_at)
        SELECT 
            i,
            c.card_number,
            1000000 + (i * 250000) as total_balance,
            0 as withdraw_amount,
            CASE WHEN i > 20 THEN CURRENT_TIMESTAMP ELSE NULL END
        FROM generate_series(1, 40) as i
        JOIN cards c ON c.card_id = i
        ON CONFLICT DO NOTHING;

        -- Reset sequence for saldos
        PERFORM setval('saldos_saldo_id_seq', (SELECT MAX(saldo_id) FROM saldos));

        -- ====================================================================
        -- 6. SEED MERCHANTS (40 Merchants: 20 Active, 20 Trashed)
        -- ====================================================================
        RAISE NOTICE '🌱 Seeding Merchants...';
        INSERT INTO merchants (merchant_id, name, api_key, user_id, status, deleted_at)
        SELECT 
            i + 1 as merchant_id,
            (ARRAY['Blue', 'Green', 'Red', 'Yellow', 'Fast', 'Smart', 'Global', 'Local', 'Happy', 'Bright'])[(i % 10) + 1] || ' ' ||
            (ARRAY['Shop', 'Store', 'Mart', 'Market', 'Hub', 'Center', 'Place', 'Corner', 'Zone', 'Point'])[((i / 10) % 10) + 1] as name,
            'api_key_' || MD5((i + 1)::TEXT) as api_key,
            (i % 40) + 1 as user_id,
            CASE (i % 3)
                WHEN 0 THEN 'pending'
                WHEN 1 THEN 'active'
                ELSE 'deactive'
            END as status,
            CASE WHEN i >= 20 THEN CURRENT_TIMESTAMP ELSE NULL END as deleted_at
        FROM generate_series(0, 39) as i
        ON CONFLICT (api_key) DO NOTHING;

        -- Reset sequence for merchants
        PERFORM setval('merchants_merchant_id_seq', (SELECT MAX(merchant_id) FROM merchants));

        -- ====================================================================
        -- 7. SEED TOPUPS (40 Topups: 20 Active, 20 Trashed)
        -- ====================================================================
        RAISE NOTICE '🌱 Seeding Topups...';
        INSERT INTO topups (topup_id, card_number, topup_amount, topup_method, topup_time, status, deleted_at)
        SELECT 
            i + 1 as topup_id,
            c.card_number,
            1000000 + (i * 200000) as topup_amount,
            CASE (i % 3)
                WHEN 0 THEN 'Bank Alpha'
                WHEN 1 THEN 'Bank Beta'
                ELSE 'Bank Gamma'
            END as topup_method,
            (CURRENT_DATE - (i || ' days')::INTERVAL)::TIMESTAMP as topup_time,
            CASE (i % 3)
                WHEN 0 THEN 'pending'
                WHEN 1 THEN 'success'
                ELSE 'failed'
            END as status,
            CASE WHEN i >= 20 THEN CURRENT_TIMESTAMP ELSE NULL END as deleted_at
        FROM generate_series(0, 39) as i
        JOIN cards c ON c.card_id = (i % 40) + 1
        ON CONFLICT DO NOTHING;

        -- Reset sequence for topups
        PERFORM setval('topups_topup_id_seq', (SELECT MAX(topup_id) FROM topups));

        -- ====================================================================
        -- 8. SEED TRANSACTIONS (40 Transactions: 20 Active, 20 Trashed)
        -- ====================================================================
        RAISE NOTICE '🌱 Seeding Transactions...';
        INSERT INTO transactions (transaction_id, card_number, amount, payment_method, merchant_id, transaction_time, status, deleted_at)
        SELECT 
            i + 1 as transaction_id,
            c.card_number,
            50000 + (i * 20000) as amount,
            (ARRAY['Bank Alpha', 'Bank Beta', 'Bank Gamma'])[(i % 3) + 1] as payment_method,
            (i % 40) + 1 as merchant_id,
            (CURRENT_DATE - (i || ' days')::INTERVAL)::TIMESTAMP as transaction_time,
            (ARRAY['pending', 'success', 'failed'])[(i % 3) + 1] as status,
            CASE WHEN i < 20 THEN CURRENT_TIMESTAMP ELSE NULL END as deleted_at
        FROM generate_series(0, 39) as i
        JOIN cards c ON c.card_id = (i % 40) + 1
        ON CONFLICT DO NOTHING;

        -- Reset sequence for transactions
        PERFORM setval('transactions_transaction_id_seq', (SELECT MAX(transaction_id) FROM transactions));

        -- ====================================================================
        -- 9. SEED TRANSFERS (40 Transfers: 20 Active, 20 Trashed)
        -- ====================================================================
        RAISE NOTICE '🌱 Seeding Transfers...';
        INSERT INTO transfers (transfer_id, transfer_from, transfer_to, transfer_amount, transfer_time, status, deleted_at)
        SELECT 
            i + 1 as transfer_id,
            c1.card_number as transfer_from,
            c2.card_number as transfer_to,
            50000 + (i * 20000) as transfer_amount,
            (CURRENT_DATE - (i || ' days')::INTERVAL)::TIMESTAMP as transfer_time,
            (ARRAY['pending', 'success', 'failed'])[(i % 3) + 1] as status,
            CASE WHEN i < 20 THEN CURRENT_TIMESTAMP ELSE NULL END as deleted_at
        FROM generate_series(0, 39) as i
        JOIN cards c1 ON c1.card_id = (i % 40) + 1
        JOIN cards c2 ON c2.card_id = ((i + 1) % 40) + 1
        ON CONFLICT DO NOTHING;

        -- Reset sequence for transfers
        PERFORM setval('transfers_transfer_id_seq', (SELECT MAX(transfer_id) FROM transfers));

        -- ====================================================================
        -- 10. SEED WITHDRAWS (40 Withdraws: 20 Active, 20 Trashed)
        -- ====================================================================
        RAISE NOTICE '🌱 Seeding Withdraws...';
        INSERT INTO withdraws (withdraw_id, card_number, withdraw_amount, withdraw_time, status, deleted_at)
        SELECT 
            i + 1 as withdraw_id,
            c.card_number,
            50000 + (i * 20000) as withdraw_amount,
            (CURRENT_DATE - (i || ' days')::INTERVAL)::TIMESTAMP as withdraw_time,
            (ARRAY['pending', 'success', 'failed'])[(i % 3) + 1] as status,
            CASE WHEN i < 20 THEN CURRENT_TIMESTAMP ELSE NULL END as deleted_at
        FROM generate_series(0, 39) as i
        JOIN cards c ON c.card_id = (i % 40) + 1
        ON CONFLICT DO NOTHING;

        -- Reset sequence for withdraws
        PERFORM setval('withdraws_withdraw_id_seq', (SELECT MAX(withdraw_id) FROM withdraws));

        -- ====================================================================
        -- SUCCESS MESSAGE
        -- ====================================================================
        RAISE NOTICE '✅ Database seeded successfully!';
        RAISE NOTICE '   - 40 users created';
        RAISE NOTICE '   - 40 cards created';
        RAISE NOTICE '   - 40 merchants created';
        RAISE NOTICE '   - 40 topups created';
        RAISE NOTICE '   - 40 transactions created';
        RAISE NOTICE '   - 40 transfers created';
        RAISE NOTICE '   - 40 withdraws created';
        RAISE NOTICE '';
        RAISE NOTICE '📝 Default credentials:';
        RAISE NOTICE '   Email format: user_[1-40]@example.com';
        RAISE NOTICE '   Password: password';
        
    ELSE
        RAISE NOTICE '⚠️  Data already exists, skipping seed';
    END IF;
END $$;
