### ERD changes

Tables: 6 removed, 17 changed, 11 added · Relationships: 9 removed, 1 changed, 11 added

| Change | What | Details |
|---|---|---|
| removed | `dim_promotion` | 3 columns |
| removed | `fct_email_sends` | 7 columns |
| removed | `fct_store_visits` | 7 columns |
| removed | `stg_hubspot_deals` | 5 columns |
| removed | `stg_zendesk_users` | 5 columns |
| removed | `stg_meta_ads_insights` | 5 columns |
| removed | `fct_orders` → `dim_promotion` | on `promotion_key` |
| removed | `fct_ad_spend` → `dim_currency` | on `currency_key` |
| removed | `fct_email_sends` → `dim_campaign` | on `campaign_key` |
| removed | `fct_email_sends` → `dim_customer` | on `customer_key` |
| removed | `fct_email_sends` → `dim_date` | on `date_key` |
| removed | `fct_support_tickets` → `dim_employee` | on `employee_key` |
| removed | `fct_store_visits` → `dim_store` | on `store_key` |
| removed | `fct_store_visits` → `dim_employee` | on `employee_key` |
| removed | `fct_store_visits` → `dim_date` | on `date_key` |
| changed | `dim_customer` | changed `customer_key` (`bigint → varchar(36)`), removed `full_name`, added `first_name`, added `last_name`, added `address`, added `loyalty_tier` |
| changed | `dim_store` | added `region_key` |
| changed | `dim_warehouse` | added `region_key` |
| changed | `fct_orders` | removed `promotion_key`, changed `amount` (`numeric(18,2) → numeric(38,6)`), added `dbt_invocation_id` |
| changed | `fct_order_items` | added `dbt_invocation_id` |
| changed | `fct_payments` | changed `amount` (`numeric(18,2) → numeric(38,6)`) |
| changed | `fct_shipments` | added `dbt_invocation_id` |
| changed | `fct_returns` | changed `amount` (`numeric(18,2) → numeric(38,6)`) |
| changed | `fct_inventory_daily` | removed `quantity`, added `on_hand_quantity`, added `reserved_quantity` |
| changed | `fct_web_sessions` | added `dbt_invocation_id` |
| changed | `fct_support_tickets` | added `agent_key` |
| changed | `fct_invoices` | changed `amount` (`numeric(18,2) → numeric(38,6)`) |
| changed | `stg_shopify_orders` | changed `payload` (`varchar → variant`), added `_synced_at` |
| changed | `stg_stripe_charges` | changed `payload` (`varchar → variant`), added `_synced_at` |
| changed | `stg_hubspot_contacts` | changed `payload` (`varchar → variant`), added `_synced_at` |
| changed | `stg_ga4_events` | changed `payload` (`varchar → variant`), added `_synced_at` |
| changed | `stg_segment_tracks` | changed `payload` (`varchar → variant`), added `_synced_at` |
| changed | `fct_subscriptions` → `dim_account` | cardinality on `account_key` |
| added | `dim_agent` | 3 columns |
| added | `dim_region` | 2 columns |
| added | `fct_agent_conversations` | 6 columns |
| added | `fct_marketing_attribution_multi_touch_weighted_by_channel_and_region_daily` | 6 columns |
| added | `ml_customer_features` | 60 columns |
| added | `int_undocumented` | 0 columns |
| added | `rpt_revenue_by_<segment>` | 2 columns |
| added | `stg_openai_usage` | 3 columns |
| added | `stg_anthropic_usage` | 3 columns |
| added | `stg_slack_messages` | 3 columns |
| added | `stg_jira_issues` | 3 columns |
| added | `fct_agent_conversations` → `dim_agent` | on `agent_key` |
| added | `fct_agent_conversations` → `dim_customer` | on `customer_key` |
| added | `fct_agent_conversations` → `dim_date` | on `date_key` |
| added | `fct_support_tickets` → `dim_agent` | on `agent_key` |
| added | `dim_store` → `dim_region` | on `region_key` |
| added | `dim_warehouse` → `dim_region` | on `region_key` |
| added | `fct_marketing_attribution_multi_touch_weighted_by_channel_and_region_daily` → `dim_campaign` | on `campaign_key` |
| added | `fct_marketing_attribution_multi_touch_weighted_by_channel_and_region_daily` → `dim_channel` | on `channel_key` |
| added | `fct_marketing_attribution_multi_touch_weighted_by_channel_and_region_daily` → `dim_region` | on `region_key` |
| added | `fct_marketing_attribution_multi_touch_weighted_by_channel_and_region_daily` → `dim_date` | on `date_key` |
| added | `ml_customer_features` → `dim_customer` | on `customer_key` |
