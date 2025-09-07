#[macro_export]
macro_rules! class {
    (
        $name:ident: 
        {$($attr:ident : $type:ty),*}:
        $($declarations:item),*
    ) => {
        pub struct $name {
            $(pub $attr : $type,)*
        }

        impl $name {
            $($declarations)*
        }
    };

    (
        $name:ident: 
        {$($attr:ident : $type:ty),*};
        {$($priv_attr:ident : $priv_type:ty),*}:
        $($declarations:item),*
    ) => {
        pub struct $name {
            $(pub $attr : $type,)*
            $($priv_attr : $priv_type,)*
        }

        impl $name {
            $($declarations)*
        }
    };

    (
        $name:ident: 
        ($($args:ident : $arg_type:ty),*) => {$($attr:ident : $type:ty),*}:
        $constructor:item,$($functions:item),*
    ) => {
        paste::paste!{
            pub struct $name {
                $(pub $attr:$type,)*
            }
            pub trait [<$name constructor>]{
                fn new($($args : $arg_type,)*) -> Self;
            }

            impl [<$name constructor>] for $name {
                $constructor
            }

            impl $name {
                $($functions)*
            }
        }
    };

    (
        $name:ident: 
        ($($args:ident : $arg_type:ty),*) => 
        {$($attr:ident : $type:ty),*};
        {$($priv_attr:ident : $priv_type:ty),*}:
        $constructor:item,$($functions:item),*
    ) => {
        paste::paste!{
            pub struct $name {
                $(pub $attr:$type,)*
                $($priv_attr:$priv_type,)*
            }
            pub trait [<$name constructor>]{
                fn new($($args : $arg_type,)*) -> Self;
            }

            impl [<$name constructor>] for $name {
                $constructor
            }

            impl $name {
                $($functions)*
            }
        }
    };
}