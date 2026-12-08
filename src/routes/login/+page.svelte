<script lang="ts">
    import { brandingStore } from '#lib/ts/themes/branding';
    import { goto } from '$app/navigation';
    import { page } from '$app/state';
    import { onMount } from 'svelte';
    import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
    import { userStore } from '#lib/ts/account/auth';
    import { fetchAuthOptions, postJson, readError, type AuthOptions } from '#lib/ts/account/auth-options';
    import AuthShell from '#lib/components/auth/AuthShell.svelte';
    import AuthField from '#lib/components/auth/AuthField.svelte';
    import FormNotice from '#lib/components/auth/FormNotice.svelte';
    import SsoButtons from '#lib/components/auth/SsoButtons.svelte';
    import EmailCodeForm from '#lib/components/auth/EmailCodeForm.svelte';
    import SignInSteps from '#lib/components/auth/SignInSteps.svelte';
    import { fetchPendingStep, isPendingStep, type PendingStep, type SignInResult } from '#lib/ts/account/sign-in';
    import { takeSignInError } from '#lib/ts/account/sign-in-error';
    import { safeRedirectPath } from '#lib/ts/site/links';

    const EMAIL_NOT_VERIFIED = 428;

    let email = $state('');
    let password = $state('');
    let errorMsg = $state(takeSignInError());
    let infoMsg = $state('');
    let needsVerification = $state(false);
    let submitting = $state(false);
    let options = $state<AuthOptions | null>(null);
    let useEmailCode = $state(false);
    let pendingStep = $state<PendingStep | null>(null);

    let passwordAvailable = $derived(options?.password_login_enabled ?? true);
    let emailCodeAvailable = $derived(options?.email_code_login_available ?? false);
    let showEmailCode = $derived(emailCodeAvailable && (useEmailCode || !passwordAvailable));

    const redirectTo = safeRedirectPath(page.url.searchParams.get('redirect'));

    async function login(e: Event) {
        e.preventDefault();
        errorMsg = '';
        infoMsg = '';
        needsVerification = false;
        submitting = true;
        try {
            const res = await postJson('/api/auth/login', { email, password });
            if (!res.ok) {
                needsVerification = res.status === EMAIL_NOT_VERIFIED;
                errorMsg = await readError(res, 'Login failed');
                return;
            }
            handleResult(await res.json());
        } catch (e: any) {
            errorMsg = e.message;
        } finally {
            submitting = false;
        }
    }

    function handleResult(result: SignInResult) {
        errorMsg = '';
        if (isPendingStep(result)) {
            pendingStep = result;
            return;
        }
        pendingStep = null;
        userStore.set(result);
        goto(redirectTo);
    }

    function restart() {
        pendingStep = null;
        password = '';
        errorMsg = '';
        goto(`/login?redirect=${encodeURIComponent(redirectTo)}`, { replaceState: true });
    }

    function switchMethod(toEmailCode: boolean) {
        useEmailCode = toEmailCode;
        errorMsg = '';
        infoMsg = '';
        needsVerification = false;
    }

    async function resendVerification() {
        const res = await postJson('/api/auth/verify-email/resend', { email });
        if (res.ok) {
            errorMsg = '';
            needsVerification = false;
            infoMsg = 'If the account needs it, a new verification email is on its way.';
        } else {
            errorMsg = await readError(res, 'Could not send the email');
        }
    }

    onMount(async () => {
        if ($userStore) { goto('/drive'); return; }
        if (page.url.searchParams.get('step') === 'continue') {
            pendingStep = await fetchPendingStep();
            if (!pendingStep) errorMsg = 'This sign-in has expired. Sign in again.';
        }
        options = await fetchAuthOptions();
    });
</script>

<svelte:head>
	<title>Login - {$brandingStore.site_name}</title>
	<meta name="description" content={`Sign in to ${$brandingStore.site_name}.`} />
</svelte:head>

<AuthShell title="Welcome back" subtitle={`Sign in to your ${$brandingStore.site_name} workspace`} siteFooter={false}>
    {#if pendingStep}
        {#key pendingStep.next_step}
            <SignInSteps step={pendingStep} onResult={handleResult} onRestart={restart} />
        {/key}
    {:else}
        {#if errorMsg}
            <FormNotice>
                {errorMsg}
                {#if needsVerification}
                    <button type="button" onclick={resendVerification} class="block mt-1 underline font-semibold">Send a new verification email</button>
                {/if}
            </FormNotice>
        {/if}
        {#if infoMsg}
            <FormNotice tone="success">{infoMsg}</FormNotice>
        {/if}
        {#if $brandingStore.login_message}
            <FormNotice tone="info"><span class="whitespace-pre-line">{$brandingStore.login_message}</span></FormNotice>
        {/if}

        {#if showEmailCode}
            <EmailCodeForm bind:email onSignedIn={handleResult} />
            {#if passwordAvailable}
                <div class="text-center -mt-2">
                    <button type="button" onclick={() => switchMethod(false)} class="text-xs font-semibold text-[var(--color-accent)] hover:underline">Sign in with a password instead</button>
                </div>
            {/if}
        {:else if passwordAvailable}
            <form class="space-y-6" onsubmit={login}>
                <div class="space-y-5">
                    <AuthField id="email" label={options?.directory_name ? `Email or ${options.directory_name} username` : 'Email address'} icon="mdi:email" type={options?.directory_name ? 'text' : 'email'} autocomplete="username" placeholder={options?.directory_name ? 'user@example.com or username' : 'user@example.com'} bind:value={email} />
                    <AuthField id="password" label="Password" icon="mdi:lock" type="password" autocomplete="current-password" placeholder="Your password" bind:value={password} />
                </div>

                {#if options?.password_reset_available}
                    <div class="text-right -mt-3">
                        <a href="/forgot-password" class="text-xs font-semibold text-[var(--color-accent)] hover:underline">Forgot your password?</a>
                    </div>
                {/if}

                <button type="submit" disabled={submitting} class="group w-full flex justify-center items-center gap-2 py-3 px-4 text-sm font-bold rounded-md text-white bg-[var(--color-accent)] hover:opacity-90 focus:outline-none transition disabled:opacity-60">
                    Sign in
                    <Icon icon="mdi:arrow-right" class="text-lg group-hover:translate-x-1 transition-transform" />
                </button>
            </form>
            {#if emailCodeAvailable}
                <div class="text-center -mt-2">
                    <button type="button" onclick={() => switchMethod(true)} class="text-xs font-semibold text-[var(--color-accent)] hover:underline">Email me a sign-in code instead</button>
                </div>
            {/if}
        {/if}

        {#if options}
            <SsoButtons providers={options.providers} redirect={redirectTo} showDivider={passwordAvailable || emailCodeAvailable} />
            {#if !passwordAvailable && !emailCodeAvailable && options.providers.length === 0}
                <FormNotice tone="info">No sign-in method is available. Contact your administrator.</FormNotice>
            {/if}
        {/if}
    {/if}

    {#snippet footer()}
        {#if options?.registration_enabled}
            <span class="text-[var(--color-ink-muted)]">New to {$brandingStore.site_name}? </span>
            <a href="/register" class="font-bold text-[var(--color-accent)] hover:underline transition-colors">Create an account</a>
        {:else}
            <span class="text-[var(--color-ink-muted)]">Need an account? Ask your administrator.</span>
        {/if}
    {/snippet}
</AuthShell>
