<script lang="ts">
	import { onMount } from 'svelte';
	import { page } from '$app/state';
	import { errorText } from '#lib/api.js';
	import * as Alert from '#lib/components/ui/alert/index.js';
	import ExercisePage from '#lib/learn/ExercisePage.svelte';
	import { learn } from '#lib/learn/learn.svelte.js';

	// Code is written on the exercise page; the system design course has
	// lessons and tasks of its own (spec 010). Which one it is, is known once
	// the courses are there, which the exercise page waits for anyway. The
	// pages of system design come only when needed, so that the exercise page
	// stays as quick to load as it was.
	const lessonPage = () => import('#lib/design/LessonPage.svelte');
	const taskPage = () => import('#lib/design/TaskPage.svelte');
	let error = $state('');
	onMount(() => {
		if (!learn.loaded) learn.load().catch((err) => (error = errorText(err)));
	});
	const course = $derived(learn.course(page.params.course));
	const id = $derived(`${page.params.course}/${page.params.exercise}`);
	const entry = $derived(course?.all.find((e) => e.id === id));
</script>

{#if error}
	<Alert.Root variant="destructive"><Alert.Description>{error}</Alert.Description></Alert.Root>
{:else if course?.kind === 'design'}
	{#if entry?.item === 'lesson'}
		{#key id}{#await lessonPage() then { default: LessonPage }}<LessonPage {course} {id} />{/await}{/key}
	{:else if entry}
		{#key id}{#await taskPage() then { default: TaskPage }}<TaskPage {course} {id} />{/await}{/key}
	{:else}
		<p class="text-muted-foreground">There is no such entry. <a class="underline" href="/{course.id}">{course.name}</a></p>
	{/if}
{:else if learn.loaded}
	<ExercisePage />
{/if}
