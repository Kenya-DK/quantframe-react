use entity::{enums::*, wish_list::*};
use service::{WishListMutation, WishListQuery};
use std::vec;
use utils::SubType;
use utils::{get_location, info, warning, Error, OperationSet};
use wf_market::enums::OrderType;

use crate::{handlers::*, utils::*, DATABASE};

// --------------------------------------------------
// Helper functions.
// --------------------------------------------------

fn log(
    component: &str,
    item: &CreateWishListItem,
    updated: &Option<Model>,
    status: &str,
    flags: &OperationSet,
    operations: &OperationSet,
) {
    let log_opts = utils::LoggerOptions::default();
    let sub_component = if operations.contains("WishListItemSold_") {
        "SoldByUrlAndSubType"
    } else if operations.contains("WishListItemBought_") {
        "BoughtByUrlAndSubType"
    } else {
        "WishListItemOperation"
    };
    match (status, updated) {
        ("NotFound", _) => info(
            format!("{component}:{sub_component}"),
            &format!(
                "Wish list item not found for URL: {} | Operations: {:?} | Flags: {:?}",
                item.wfm_url, operations.operations, flags.operations
            ),
            &log_opts.set_enable(!flags.contains("DisableNotFoundLog")),
        ),

        (_, Some(updated)) => info(
            format!("{component}:{sub_component}"),
            &format!(
                "Bought wish list item: {} | Quantity: {} | Status: {} | Operations: {:?} | Flags: {:?}",
                updated.item_name, updated.quantity, status, operations.operations, flags.operations
            ),
            &log_opts.set_enable(!flags.contains("DisableBoughtLog")),
        ),

        ("Deleted", _) => info(
            format!("{component}:{sub_component}"),
            &format!(
                "Deleted wish list item: {} | Quantity: {} | Status: {} | Operations: {:?} | Flags: {:?}",
                item.item_name, item.quantity, status, operations.operations, flags.operations
            ),
            &log_opts.set_enable(!flags.contains("DisableDeletedLog")),
        ),

        ("Updated", _) => info(
            format!("{component}:{sub_component}"),
            &format!(
                "Updated wish list item: {} | Quantity: {} | Status: {} | Operations: {:?} | Flags: {:?}",
                item.item_name, item.quantity, status, operations.operations, flags.operations
            ),
            &log_opts.set_enable(!flags.contains("DisableUpdatedLog")),
        ),

        ("Created", _) => info(
            format!("{component}:{sub_component}"),
            &format!(
                "Created wish list item: {} | Quantity: {} | Status: {} | Operations: {:?} | Flags: {:?}",
                item.item_name, item.quantity, status, operations.operations, flags.operations
            ),
            &log_opts.set_enable(!flags.contains("DisableCreatedLog")),
        ),

        ("Complete", _) => info(
            format!("{component}:{sub_component}"),
            &format!(
                "Completed wish list item: {} | Quantity: {} | Status: {} | Operations: {:?} | Flags: {:?}",
                item.item_name, item.quantity, status, operations.operations, flags.operations
            ),
            &log_opts.set_enable(!flags.contains("DisableCompleteLog")),
        ),

        _ => {
            warning(
                format!("{component}:{sub_component}"),
                &format!(
                    "Unhandled status: {} for wish list item: {} | Operations: {:?} | Flags: {:?}",
                    status, item.item_name, operations.operations, flags.operations
                ),
                &log_opts,
            );
        }
    }
}
async fn sync_wfm(
    item: &CreateWishListItem,
    order_type: OrderType,
    operations: &mut OperationSet,
    file: &str,
) -> Result<(), Error> {
    let status = handle_wfm_item(
        &item.wfm_id,
        &item.sub_type,
        item.quantity,
        order_type,
        OperationSet::from(vec!["ForceOrderSync"]),
    )
    .await
    .map_err(|e| e.with_location(get_location!()).log(file))?;

    operations.add(format!("WFMItem_{status}"));
    Ok(())
}

/// Handles wish list operations (add/remove) with WFM integration
pub async fn handle_wish_list_by_entity(
    mut item: CreateWishListItem,
    user_name: impl Into<String>,
    order_type: OrderType,
    flags: &OperationSet,
) -> Result<(OperationSet, Model), Error> {
    let conn = DATABASE.get().unwrap();
    let component = "HandleWishListItem";
    let file = "handle_wish_list_item.log";

    let mut operations = OperationSet::new();

    // --------------------------------------------------
    // Validate
    // --------------------------------------------------
    item.validate().map_err(|e| {
        let err = e.clone();
        err.with_location(get_location!()).log(file);
        e
    })?;

    let mut model = item.to_model();

    // --------------------------------------------------
    // Wishlist mutation (buy / sell)
    // --------------------------------------------------
    match order_type {
        OrderType::Buy => {
            let (s_operation, updated_item) = WishListMutation::bought_by_url_and_sub_type(
                conn,
                &item.wfm_url,
                item.sub_type.clone(),
                item.quantity,
            )
            .await
            .map_err(|e| e.with_location(get_location!()).log(file))?;

            operations.add(format!("WishListItemBought_{s_operation}"));
            log(
                component,
                &item,
                &updated_item,
                &s_operation,
                flags,
                &operations,
            );
            if let Some(updated) = updated_item {
                model = updated;
            }
        }

        OrderType::Sell => {
            let (s_operation, created_item) = WishListMutation::add_item(conn, model)
                .await
                .map_err(|e| e.with_location(get_location!()).log(file))?;

            operations.add(format!("WishListItemSold_{s_operation}"));
            log(component, &item, &None, &s_operation, flags, &operations);

            model = created_item;
        }
    }

    // --------------------------------------------------
    // Early return from flags
    // --------------------------------------------------
    if flags
        .iter()
        .find_map(|f| f.strip_prefix("ReturnOn:"))
        .map(|suffix| operations.ends_with(suffix))
        .unwrap_or(false)
    {
        operations.add("EarlyReturnFlagTriggered");
        log(component, &item, &None, "Complete", flags, &operations);
        return Ok((operations, model));
    }

    // --------------------------------------------------
    // WFM sync (non-fatal: transaction below must still be recorded)
    // --------------------------------------------------
    match sync_wfm(&item, order_type, &mut operations, file).await {
        Ok(()) => {}
        Err(_e) => {
            operations.add("WFMItem_Failed");
        }
    }

    // --------------------------------------------------
    // Transaction
    // --------------------------------------------------

    if item.bought.unwrap_or(0) <= 0 {
        operations.add("PriceZeroNoTransaction");
        log(component, &item, &None, "Complete", flags, &operations);
        return Ok((operations, model));
    }
    let mut tx = item.to_transaction(user_name).map_err(|e| {
        Error::new(
            "HandleWishListItem:ToTransaction",
            format!("Failed to create transaction: {e}"),
            get_location!(),
        )
        .log(file)
    })?;

    if order_type == OrderType::Sell {
        tx.transaction_type = TransactionType::Sale;
    }

    handle_transaction(tx, flags)
        .await
        .map_err(|e| e.with_location(get_location!()).log(file))?;

    log(component, &item, &None, "Complete", flags, &operations);
    Ok((operations, model))
}

/// Handles wish list operations (add/remove) with WFM integration
pub async fn handle_wish_list(
    wfm_url: impl Into<String>,
    sub_type: &Option<SubType>,
    quantity: i64,
    price: i64,
    user_name: impl Into<String>,
    order_type: OrderType,
    flags: &OperationSet,
) -> Result<(OperationSet, Model), Error> {
    handle_wish_list_by_entity(
        CreateWishListItem::new(wfm_url, sub_type.clone(), quantity).set_bought(price),
        user_name,
        order_type,
        flags,
    )
    .await
    .map_err(|e| e.with_location(get_location!()))
}

pub async fn is_wish_list_item(
    wfm_url: impl Into<String>,
    sub_type: &Option<SubType>,
) -> Result<bool, Error> {
    let conn = DATABASE.get().unwrap();
    let item =
        WishListQuery::find_by_url_name_and_sub_type(conn, &wfm_url.into(), sub_type.clone())
            .await?;
    Ok(item.is_some())
}
